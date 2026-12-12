// The chapter stopwatch: counts while the case is open and unsolved,
// stops when it is solved or the robot plays, resets on restart and pauses
// on other screens. Each test starts in the first chapter (the ticket
// launch) with nothing stored, on Playwright's fake clock so minutes pass
// at once.

import { test, before, after, beforeEach, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { AUTH, RL, ROUTE, chooseChapter, keyboard, launch, mouse, openApp, serveDist } from './app.mjs';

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
  page = await openApp(browser, server.url, { clock: true });
});

afterEach(async (t) => {
  if (t.passed === false) {
    await mkdir('artifacts', { recursive: true });
    await page.screenshot({ path: `artifacts/${t.name.replace(/\W+/g, '-')}.png` });
  }
  await page.close();
  assert.deepEqual(page.problems, [], 'console errors');
});

const timer = () => page.textContent('[data-testid=timer]');
// Jumps the clock ahead and lets the header's next tick show it.
async function wait(ms) {
  await page.clock.fastForward(ms);
  await page.waitForTimeout(400);
}
// Seconds the header shows, `mm:ss` read back.
async function shown() {
  const [, minutes, seconds] = (await timer()).match(/^Süre (\d\d):(\d\d)$/);
  return Number(minutes) * 60 + Number(seconds);
}
const solve = async () => {
  await mouse.append(page, RL);
  await mouse.append(page, AUTH);
  await mouse.append(page, ROUTE);
};

test('it starts at zero, counts up, and keeps its time on undo', async () => {
  assert.ok((await shown()) <= 1, 'starts at 00:00');
  assert.equal(await page.getAttribute('[data-testid=timer]', 'role'), 'timer');
  assert.equal(await page.getAttribute('[data-testid=timer]', 'aria-live'), null);

  await wait(65_000);
  const counted = await shown();
  assert.ok(counted >= 65 && counted <= 70, `counted ${counted}`);

  await mouse.append(page, AUTH);
  await keyboard.undo(page);
  assert.ok((await shown()) >= counted, 'undo keeps the time');
});

test('solving stops it and the summary shows the time', async () => {
  await wait(125_000);
  await solve();
  assert.equal(await page.textContent('[data-testid=chapter-status]'), '✓ Vaka çözüldü');
  const final = await shown();
  assert.ok(final >= 125, `counted ${final}`);

  await wait(30_000);
  assert.equal(await shown(), final, 'stopped');
  const clock = (await timer()).replace('Süre ', '');
  assert.equal(await page.textContent('[data-testid=summary-time]'), `Süre: ${clock}.`);
});

test('a restart starts it again from zero', async () => {
  await mouse.append(page, AUTH);
  await wait(90_000);
  assert.ok((await shown()) >= 90);
  page.once('dialog', (dialog) => dialog.accept());
  await page.click('[data-testid=restart]');
  await page.waitForTimeout(200);
  assert.ok((await shown()) <= 1, 'back to 00:00');
});

test('another screen pauses it and coming back resumes it', async () => {
  await wait(40_000);
  const before = await shown();
  await page.click('[data-testid=nav-library]');
  await wait(300_000);
  await chooseChapter(page, 0);
  const after = await shown();
  assert.ok(after >= before && after <= before + 3, `before ${before}, after ${after}`);
  await wait(10_000);
  assert.ok((await shown()) >= after + 10, 'counts again');
});

test('the robot stops it and its time does not count', async () => {
  await wait(20_000);
  page.once('dialog', (dialog) => dialog.accept());
  await page.click('[data-testid=robot]');
  const stopped = await shown();
  await page.waitForFunction(
    () => document.querySelector('[data-testid=chapter-status]').textContent === '✓ Robot çözdü',
    null,
    { timeout: 20_000 },
  );
  await wait(60_000);
  assert.ok((await shown()) <= stopped + 1, 'stopped when the robot started');
  assert.match(await page.textContent('[data-testid=summary]'), /süresi geçerli sayılmaz/);
  assert.equal(await page.locator('[data-testid=summary-time]').count(), 0);
});

test('hidden in the settings, it leaves the header but still counts', async () => {
  await page.click('[data-testid=nav-settings]');
  await page.uncheck('[data-testid=setting-timer]');
  await chooseChapter(page, 0);
  assert.equal(await page.locator('[data-testid=timer]').count(), 0);

  await wait(75_000);
  await solve();
  assert.match(await page.textContent('[data-testid=summary-time]'), /^Süre: 01:1\d\.$/);

  await page.click('[data-testid=nav-settings]');
  await page.check('[data-testid=setting-timer]');
  await chooseChapter(page, 0);
  assert.match(await timer(), /^Süre 01:1\d$/);
});
