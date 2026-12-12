// The glossary: the page, and bold terms of the case text that open
// their explanation. Each test starts on the home screen with nothing
// stored; the first chapter is the ticket launch.

import { test, before, after, beforeEach, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { enterChapter, launch, openApp, serveDist } from './app.mjs';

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

const terms = () => page.$$eval('.glossary-entry dt', (nodes) => nodes.map((node) => node.textContent));
const count = () => page.textContent('[data-testid=glossary-count]');
const popups = () =>
  page.$$eval('[data-testid=case-panel] [data-testid=term-popup]', (nodes) =>
    nodes.filter((node) => !node.hidden).map((node) => node.querySelector('.term-popup-title').textContent));
const focusedIn = (selector) => page.evaluate((selector) => !!document.activeElement?.closest(selector), selector);

async function openGlossary() {
  await page.click('[data-testid=nav-glossary]');
  await page.waitForSelector('[data-testid=glossary]');
}

test('the glossary lists every term in Turkish alphabetical order, under its letter', async () => {
  await openGlossary();
  const all = await terms();
  assert.ok(all.length >= 20, `${all.length} terms`);
  const sorted = [...all].sort((a, b) => a.localeCompare(b, 'tr'));
  assert.deepEqual(all, sorted);
  assert.equal(await count(), `${all.length} terim`);
  const letters = await page.$$eval('.glossary-group h2', (nodes) => nodes.map((node) => node.textContent));
  assert.deepEqual(letters, [...new Set(all.map((term) => term[0]))]);
});

test('search finds terms and definitions on any keyboard', async () => {
  await openGlossary();
  await page.fill('[data-testid=glossary-search]', 'GECIDI');
  // The term, and a definition that mentions it.
  assert.deepEqual(await terms(), ['Ağ geçidi (API Gateway)', 'İstek zinciri']);
  await page.fill('[data-testid=glossary-search]', 'iki kez');
  assert.ok((await terms()).includes('Yeniden deneme (retry)'));
  await page.fill('[data-testid=glossary-search]', 'blokzincir');
  assert.deepEqual(await terms(), []);
  assert.equal(await count(), 'Aramana uyan terim yok.');
});

test('an entry links to the chapters it appears in', async () => {
  await openGlossary();
  const chapters = page.locator('[data-testid=glossary-rate-limiting] .glossary-chapters button');
  assert.deepEqual(await chapters.allTextContents(), ['Bilet satışında açılış trafiği']);
  await chapters.first().click();
  await page.waitForSelector('[data-testid=case-panel]');
  assert.equal(await page.textContent('h1'), 'Bilet satışında açılış trafiği');
});

test('a bold term opens its explanation; Esc closes it and returns to the term', async () => {
  await enterChapter(page);
  const term = page.locator('[data-testid=case-panel] [data-glossary=connection-pool]');
  assert.equal(await term.getAttribute('aria-expanded'), 'false');
  await term.click();
  assert.deepEqual(await popups(), ['Bağlantı havuzu']);
  assert.equal(await term.getAttribute('aria-expanded'), 'true');
  assert.ok(await focusedIn('[data-testid=term-popup]'));
  // It opens right under the term, inside the panel.
  const [termBox, popupBox] = [await term.boundingBox(), await page.locator('[data-testid=term-popup]:not([hidden])').boundingBox()];
  assert.ok(popupBox.y >= termBox.y + termBox.height && popupBox.y < termBox.y + termBox.height + 12, 'below the term');

  await page.keyboard.press('Escape');
  assert.deepEqual(await popups(), []);
  assert.ok(await focusedIn('[data-glossary=connection-pool]'));

  // Enter opens it again, from the keyboard.
  await page.keyboard.press('Enter');
  assert.deepEqual(await popups(), ['Bağlantı havuzu']);
  await page.click('[data-testid=term-popup]:not([hidden]) .term-popup-close');
  assert.deepEqual(await popups(), []);
});

test('one explanation at a time; clicking elsewhere closes it', async () => {
  await enterChapter(page);
  await page.click('[data-testid=case-panel] [data-glossary=connection-pool]');
  await page.click('[data-testid=case-panel] [data-glossary=rate-limiting]');
  assert.deepEqual(await popups(), ['Kota (rate limiting)']);
  await page.click('[data-testid=task]');
  assert.deepEqual(await popups(), []);
});

test('terms without an entry stay plain bold text', async () => {
  await enterChapter(page);
  const plain = await page.$$eval('[data-testid=case-panel] strong.term:not(:has(button))', (nodes) => nodes.length);
  const linked = await page.$$eval('[data-testid=case-panel] strong.term button', (nodes) => nodes.length);
  assert.ok(linked >= 8, `${linked} linked terms`);
  assert.equal(plain + linked, 10);
});
