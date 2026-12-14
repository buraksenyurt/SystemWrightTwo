// The home screen, the top bar and the chapter library: topics,
// search, status and difficulty filters. Each test starts on the home
// screen with an empty save.

import { test, before, after, beforeEach, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { AUTH, enterChapter, launch, mouse, openApp, serveDist } from './app.mjs';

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

/** Chapter ids on the library page, in order. */
const cards = () =>
  page.$$eval('[data-testid=chapter-card]', (nodes) => nodes.map((node) => node.dataset.chapter));

/** Topic ids on the library page and how many chapters each shows. */
const topics = () =>
  page.$$eval('section.topic', (nodes) =>
    nodes.map((node) => [node.dataset.topic, node.querySelectorAll('[data-testid=chapter-card]').length]));

async function openLibrary() {
  await page.click('[data-testid=nav-library]');
  await page.waitForSelector('[data-testid=library]');
}

test('a new player starts from the home screen with the first chapter', async () => {
  assert.equal(await text('[data-testid=continue]'), 'İlk bölümle başla');
  assert.equal(await text('[data-testid=home-library] .menu-text'), '6 bölüm · 0 tamamlandı');
  await enterChapter(page);
  assert.equal(await text('[data-testid=chapter-title]'), 'Bilet satışında açılış trafiği');
});

test('the top bar leads home, and "Devam et" returns to the chapter played last', async () => {
  await openLibrary();
  await page.click('[data-testid=chapter-card][data-chapter=order-confirmation]');
  await page.waitForSelector('.blocklySvg');
  await page.click('[data-testid=nav-home]');
  await page.waitForSelector('[data-testid=home]');
  assert.equal(await text('[data-testid=continue]'), 'Devam et');
  assert.match(await text('.continue-chapter'), /^Sipariş onayı · Başlanmadı$/);
  await enterChapter(page);
  assert.equal(await text('[data-testid=chapter-title]'), 'Sipariş onayı');
});

test('the library groups chapters by topic in topic order', async () => {
  await openLibrary();
  assert.deepEqual(await topics(), [['traffic', 1], ['async', 1], ['design-principles', 3], ['distributed', 1]]);
  assert.equal(await text('[data-testid=library-count]'), '6 / 6 bölüm');
  assert.deepEqual(
    await page.$$eval('[data-testid=chapter-difficulty]', (nodes) => nodes.map((node) => node.textContent)),
    ['Giriş', 'Orta', 'Giriş', 'Giriş', 'Orta', 'Orta'],
  );
});

test('search ignores case and Turkish letters', async () => {
  await openLibrary();
  await page.fill('[data-testid=library-search]', 'OGRENCI');
  assert.deepEqual(await cards(), ['layered-discount']);
  assert.equal(await text('[data-testid=library-count]'), '1 / 6 bölüm');
  await page.fill('[data-testid=library-search]', 'bağımlılık');
  assert.deepEqual(await cards(), ['payment-dependency-inversion']);
});

test('status and difficulty filters combine with the search', async () => {
  await enterChapter(page);
  await mouse.append(page, AUTH);
  await openLibrary();
  assert.equal(
    await text('[data-testid=chapter-card][data-chapter=ticket-launch] [data-testid=chapter-state]'),
    'Devam ediyor',
  );
  await page.selectOption('[data-testid=library-status]', 'in-progress');
  assert.deepEqual(await cards(), ['ticket-launch']);
  await page.selectOption('[data-testid=library-status]', 'not-started');
  await page.selectOption('[data-testid=library-difficulty]', 'intermediate');
  assert.deepEqual(await cards(), ['order-confirmation', 'payment-dependency-inversion', 'partition-stock']);
  await page.fill('[data-testid=library-search]', 'sipariş');
  assert.deepEqual(await cards(), ['order-confirmation']);
});

test('no match offers to clear the filters, which are kept across a chapter', async () => {
  await openLibrary();
  await page.selectOption('[data-testid=library-difficulty]', 'advanced');
  assert.deepEqual(await cards(), []);
  assert.match(await text('[data-testid=library-empty]'), /uyan bölüm yok/);

  await page.selectOption('[data-testid=library-difficulty]', 'beginner');
  await page.click('[data-testid=chapter-card][data-chapter=layered-discount]');
  await page.waitForSelector('.blocklySvg');
  await openLibrary();
  assert.equal(await page.inputValue('[data-testid=library-difficulty]'), 'beginner');
  assert.deepEqual(await cards(), ['ticket-launch', 'layered-discount', 'invoice-single-responsibility']);

  await page.selectOption('[data-testid=library-difficulty]', 'advanced');
  await page.click('[data-testid=library-empty] button');
  assert.equal((await cards()).length, 6);
});

test('the library works with the keyboard', async () => {
  await openLibrary();
  await page.focus('[data-testid=library-search]');
  await page.keyboard.type('fatura');
  for (let i = 0; i < 4; i++) await page.keyboard.press('Tab');
  assert.equal(await page.evaluate(() => document.activeElement.dataset.chapter), 'invoice-single-responsibility');
  await page.keyboard.press('Enter');
  await page.waitForSelector('.blocklySvg');
  assert.equal(await text('[data-testid=chapter-title]'), 'Fatura sınıfını bölmek');
});
