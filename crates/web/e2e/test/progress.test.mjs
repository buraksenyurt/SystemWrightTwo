// Saved progress: the attempt, the chapter played last and completed
// chapters survive a reload, the way they survive restarting the desktop
// app. Each test gets a fresh browser context, so an empty localStorage.

import { test, before, after, beforeEach, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import {
  AUTH, RL, ROUTE, chain, chooseChapter, enterChapter, launch, mouse, openApp, screen, serveDist,
} from './app.mjs';

const KEY = 'systemwright.save';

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

/** Reloads the app, which opens on the home screen, and continues. */
async function reload() {
  await page.reload();
  await enterChapter(page);
}

const notice = () => page.textContent('[data-testid=notice]').catch(() => null);
const title = () => page.textContent('[data-testid=chapter-title]');
/** The status a chapter's card in the library shows. */
async function chapterState(index) {
  await page.click('[data-testid=nav-library]');
  const state = await page.textContent(
    `[data-testid=chapter-card][data-index="${index}"] [data-testid=chapter-state]`,
  );
  await page.click(`[data-testid=chapter-card][data-index="${index}"]`);
  await page.waitForSelector('.blocklySvg');
  return state;
}

test('the attempt survives a reload with its score and undo history', async () => {
  await mouse.append(page, AUTH);
  await mouse.append(page, RL);
  await reload();
  assert.deepEqual(await chain(page), [AUTH, RL]);
  const shown = await screen(page);
  assert.equal(shown.score, 'Puan: 5');
  assert.equal(shown.moves, 2);
  assert.equal(await notice(), 'Kaldığın yerden devam ediyorsun.');

  await page.click('[data-testid=undo]');
  await page.waitForTimeout(150);
  assert.deepEqual(await chain(page), [AUTH]);
  assert.equal((await screen(page)).score, 'Puan: 10');
});

test('the app opens on the chapter played last', async () => {
  await chooseChapter(page, 1);
  await reload();
  assert.equal(await title(), 'Sipariş onayı');

});

test('a completed chapter keeps its mark and best score after a restart', async () => {
  for (const block of [RL, AUTH, ROUTE]) await mouse.append(page, block);
  assert.equal((await screen(page)).score, 'Puan: 50');
  assert.equal(await chapterState(0), 'Tamamlandı · en iyi 50/50');

  page.once('dialog', (dialog) => dialog.accept());
  await page.click('[data-testid=restart]');
  await page.waitForTimeout(150);
  await reload();
  assert.deepEqual(await chain(page), []);
  assert.equal((await screen(page)).attempt, 'Deneme 2');
  assert.equal(await chapterState(0), 'Tamamlandı · en iyi 50/50');
  assert.equal(await chapterState(1), 'Başlanmadı');
});

test('a broken save is ignored', async () => {
  await page.evaluate((key) => localStorage.setItem(key, '{not json'), KEY);
  await reload();
  assert.deepEqual(await chain(page), []);
  assert.equal((await screen(page)).score, 'Puan: 0');
});

test('saved moves the chapter no longer accepts start the attempt empty', async () => {
  const save = {
    version: 1,
    last_chapter: 'ticket-launch',
    chapters: {
      'ticket-launch': {
        completed: false,
        attempt: 3,
        moves: [{ type: 'place', block: 'removed-block', to: { zone: 'request-chain', index: 0 } }],
      },
    },
  };
  await page.evaluate(([key, value]) => localStorage.setItem(key, value), [KEY, JSON.stringify(save)]);
  await reload();
  assert.deepEqual(await chain(page), []);
  assert.equal((await screen(page)).attempt, 'Deneme 3');
  assert.match(await notice(), /güncel haliyle uyuşmadığı/);
});
