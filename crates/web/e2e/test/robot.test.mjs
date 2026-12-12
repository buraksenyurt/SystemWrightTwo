// The robot: finishes the case from the player's design, one visible
// move at a time, and the attempt does not count as completed. Each test
// starts in the first chapter (the ticket launch) with nothing stored.

import { test, before, after, beforeEach, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { AUTH, CACHE, RL, ROUTE, chain, launch, mouse, openApp, screen, serveDist } from './app.mjs';

let server, browser, page;

before(async () => {
  server = await serveDist();
  browser = await launch();
});

after(async () => {
  await browser?.close();
  server?.close();
});

beforeEach(async () => {
  page = await openApp(browser, server.url);
});

afterEach(async (t) => {
  if (t.passed === false) {
    await mkdir('artifacts', { recursive: true });
    await page.screenshot({ path: `artifacts/${t.name.replace(/\W+/g, '-')}.png` });
  }
  await page.close();
  assert.deepEqual(page.problems, [], 'console errors');
});

const status = () => page.textContent('[data-testid=chapter-status]');
const robotButton = () => page.locator('[data-testid=robot]');

async function runRobot() {
  page.once('dialog', (dialog) => dialog.accept());
  await robotButton().click();
}

test('the robot fixes the design one move at a time, and the editor waits', async () => {
  await mouse.append(page, AUTH);
  await mouse.append(page, CACHE);
  const started = Date.now();
  await runRobot();

  // While it works: no editing, no undo or restart.
  assert.equal(await robotButton().textContent(), 'Robot çalışıyor…');
  assert.ok(await robotButton().isDisabled());
  assert.ok(await page.locator('[data-testid=undo]').isDisabled());
  assert.ok(await page.locator('[data-testid=restart]').isDisabled());
  assert.equal(await page.getAttribute('.editor-frame', 'inert'), '');

  await page.waitForFunction(
    () => document.querySelector('[data-testid=chapter-status]').textContent === '✓ Robot çözdü',
    null,
    { timeout: 20_000 },
  );
  // Cache out, rate limiter to the front, routing at the end: three moves
  // the player can follow.
  assert.ok(Date.now() - started > 2500, 'moves are animated');
  assert.deepEqual(await chain(page), [RL, AUTH, ROUTE]);
  assert.equal((await screen(page)).score, 'Puan: 50');
  assert.equal(await page.getAttribute('.editor-frame', 'inert'), null);
  assert.equal(await robotButton().textContent(), 'Robota çözdür');
  assert.ok(await robotButton().isDisabled(), 'nothing left to solve');
  assert.match(await page.textContent('[data-testid=notice]'), /Robot vakayı çözdü/);
  assert.match(await page.textContent('[data-testid=summary]'), /Robot vakayı \d+ hamlede, 50 puanla çözdü/);
  assert.equal(await page.locator('[data-testid=chapter-complete]').count(), 0);
  // Each robot move is explained like the player's own.
  assert.match(await page.textContent('[data-testid=move-headline]'), /Route to Ticket Service/);
});

test('a robot solution is not a completion, and a restart lets the player try', async () => {
  await runRobot();
  await page.waitForFunction(
    () => document.querySelector('[data-testid=chapter-status]').textContent === '✓ Robot çözdü',
    null,
    { timeout: 20_000 },
  );
  await page.click('[data-testid=nav-library]');
  const state = '[data-testid=chapter-card][data-chapter=ticket-launch] [data-testid=chapter-state]';
  assert.equal((await page.textContent(state)).trim(), 'Devam ediyor');

  // It is remembered across a restart of the app.
  await page.reload();
  await page.click('[data-testid=continue]');
  await page.waitForSelector('[data-testid=chapter-status]');
  assert.equal(await status(), '✓ Robot çözdü');

  page.once('dialog', (dialog) => dialog.accept());
  await page.click('[data-testid=restart]');
  assert.equal(await status(), 'Bileşen 0/3 · Sıra 0/2');
  assert.ok(await robotButton().isEnabled());
  await mouse.append(page, RL);
  await mouse.append(page, AUTH);
  await mouse.append(page, ROUTE);
  assert.equal(await status(), '✓ Vaka çözüldü');
  await page.click('[data-testid=nav-library]');
  assert.match(await page.textContent(state), /^\s*Tamamlandı · en iyi 50\/50/);
});

test('declining the question changes nothing', async () => {
  await mouse.append(page, AUTH);
  page.once('dialog', (dialog) => dialog.dismiss());
  await robotButton().click();
  await page.waitForTimeout(300);
  assert.deepEqual(await chain(page), [AUTH]);
  assert.equal(await robotButton().textContent(), 'Robota çözdür');
  assert.equal(await page.getAttribute('.editor-frame', 'inert'), null);
});
