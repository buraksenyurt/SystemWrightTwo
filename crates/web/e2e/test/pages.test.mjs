// The menu's pages: Nasıl oynanır, Hakkında and İlerleme, reached
// from the top bar and the home screen. Each test starts on the home
// screen with an empty save.

import { test, before, after, beforeEach, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { AUTH, RL, ROUTE, chain, enterChapter, launch, mouse, openApp, screen, serveDist } from './app.mjs';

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
  page = await openApp(browser, server.url, { enter: false });
});

afterEach(async (t) => {
  if (t.passed === false) {
    await mkdir('artifacts', { recursive: true });
    await page.screenshot({ path: `artifacts/${t.name.replace(/\W+/g, '-')}.png` });
  }
  await page.close();
  assert.deepEqual(page.problems, [], 'console errors');
});

const text = async (selector) => (await page.textContent(selector)).trim();
const all = (selector) => page.$$eval(selector, (nodes) => nodes.map((node) => node.textContent.trim()));

async function open(nav, testid) {
  await page.click(`[data-testid=${nav}]`);
  await page.waitForSelector(`[data-testid=${testid}]`);
}

test('the top bar and the home screen open every page, and the page heading gets focus', async () => {
  const pages = [
    ['nav-library', 'library', 'Bölümler'],
    ['nav-progress', 'progress', 'İlerleme'],
    ['nav-help', 'help', 'Nasıl oynanır'],
    ['nav-about', 'about', 'Hakkında'],
  ];
  for (const [nav, testid, heading] of pages) {
    await open(nav, testid);
    assert.equal(await text(`[data-testid=${testid}] h1`), heading);
    assert.equal(await page.getAttribute(`[data-testid=${nav}]`, 'aria-current'), 'page');
    assert.equal(await page.evaluate(() => document.activeElement.tagName), 'H1');
  }
  for (const [card, testid] of [['home-progress', 'progress'], ['home-help', 'help'], ['home-about', 'about']]) {
    await open('nav-home', 'home');
    await open(card, testid);
  }
});

test('the help page shows the scoring and the same shortcuts as the editor', async () => {
  await open('nav-help', 'help');
  assert.deepEqual(await all('[data-testid=points-table] td.points'), ['+10', '0', '−15', '−5']);
  // The same kinds the header counts by.
  assert.deepEqual(await all('[data-testid=condition-kinds] dt'), ['Bileşen', 'Sıra', 'Yerleşim']);
  const onHelp = await all('[data-testid=help] .shortcut-list dt');
  await open('nav-home', 'home');
  await enterChapter(page);
  const inEditor = await all('[data-testid=keyboard-help] .shortcut-list dt');
  assert.ok(onHelp.length > 5);
  assert.deepEqual(onHelp, inEditor);
});

test('the about page shows the version', async () => {
  await open('nav-about', 'about');
  assert.match(await text('[data-testid=version]'), /^Sürüm \d+\.\d+\.\d+$/);
});

test('the progress page follows the save and opens chapters', async () => {
  await open('nav-progress', 'progress');
  assert.match(await text('[data-testid=progress-total]'), /0 \/ 6$/);
  assert.equal((await all('[data-testid=progress-topic]')).length, 4);
  assert.deepEqual(await all('[data-testid=progress-status]'), Array(6).fill('Başlanmadı'));

  await page.click('[data-testid=progress-table] tr[data-index="0"] button');
  await page.waitForSelector('.blocklySvg');
  for (const block of [RL, AUTH, ROUTE]) await mouse.append(page, block);
  await open('nav-progress', 'progress');
  assert.match(await text('[data-testid=progress-total]'), /1 \/ 6$/);
  assert.match(await text('[data-testid=progress-topic]'), /^Trafik ve dayanıklılık\s*1 \/ 1$/);
  assert.equal(await text('[data-testid=progress-table] tr[data-index="0"] [data-testid=progress-best]'), '50 / 50');
  assert.match(await text('[data-testid=progress-points]'), /^En iyi puanların toplamı: 50 \/ \d+$/);
});

test('visiting a page during a chapter keeps the attempt', async () => {
  await enterChapter(page);
  await mouse.append(page, AUTH);
  await open('nav-help', 'help');
  await open('nav-home', 'home');
  await enterChapter(page);
  assert.deepEqual(await chain(page), [AUTH]);
  assert.equal((await screen(page)).score, 'Puan: 10');
});
