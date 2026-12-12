// The settings page: theme, case text size, hint highlighting and
// resetting progress. Each test starts on the home screen with nothing
// stored.

import { test, before, after, beforeEach, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { AUTH, chain, enterChapter, launch, mouse, openApp, screen, serveDist } from './app.mjs';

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

const root = (name) => page.getAttribute('html', name);
const background = () => page.evaluate(() => getComputedStyle(document.body).backgroundColor);

async function openSettings() {
  await page.click('[data-testid=nav-settings]');
  await page.waitForSelector('[data-testid=settings]');
}

async function reloadHome() {
  await page.reload();
  await page.waitForSelector('[data-testid=home]');
}

const choose = (setting, value) => page.check(`[data-testid=setting-${setting}] input[value="${value}"]`);

test('the theme applies at once, follows the system by default and is kept', async () => {
  await page.emulateMedia({ colorScheme: 'light' });
  assert.equal(await root('data-theme'), null);
  assert.equal(await background(), 'rgb(255, 255, 255)');
  await page.emulateMedia({ colorScheme: 'dark' });
  assert.equal(await background(), 'rgb(23, 24, 27)');

  await openSettings();
  await choose('theme', 'light');
  assert.equal(await root('data-theme'), 'light');
  assert.equal(await background(), 'rgb(255, 255, 255)');
  await choose('theme', 'dark');
  await reloadHome();
  await page.emulateMedia({ colorScheme: 'light' });
  assert.equal(await root('data-theme'), 'dark');
  assert.equal(await background(), 'rgb(23, 24, 27)');

  // The editor follows the page.
  await enterChapter(page);
  assert.equal(await page.evaluate(() => Blockly.getMainWorkspace().getTheme().name), 'systemwright-dark');
});

test('the case text size changes the case panel and is kept', async () => {
  const caseSize = () =>
    page.evaluate(() => getComputedStyle(document.querySelector('[data-testid=case-panel] p')).fontSize);
  await enterChapter(page);
  const normal = parseFloat(await caseSize());
  await openSettings();
  await choose('case-size', 'x-large');
  await reloadHome();
  assert.equal(await root('data-case-size'), 'x-large');
  await enterChapter(page);
  assert.equal(parseFloat(await caseSize()), normal * 1.28);
});

test('turning hints off shows them as plain text, terms stay bold', async () => {
  const highlighted = () =>
    page.$$eval('[data-testid=case-panel] [data-emphasis=hint]', (nodes) =>
      nodes.filter((node) => node.classList.contains('hint')).length);
  await enterChapter(page);
  const hints = await highlighted();
  assert.ok(hints > 0);

  await openSettings();
  await page.uncheck('[data-testid=setting-hints]');
  await page.click('[data-testid=nav-home]');
  await enterChapter(page);
  assert.equal(await highlighted(), 0);
  assert.ok((await page.$$('[data-testid=case-panel] strong.term')).length > 0);
  const style = await page.$eval('[data-testid=case-panel] [data-emphasis=hint]', (node) => getComputedStyle(node).backgroundColor);
  assert.equal(style, 'rgba(0, 0, 0, 0)');

  await openSettings();
  await page.check('[data-testid=setting-hints]');
  await page.click('[data-testid=nav-home]');
  await enterChapter(page);
  assert.equal(await highlighted(), hints);
});

test('resetting progress asks first, clears the save and keeps the settings', async () => {
  await enterChapter(page);
  await mouse.append(page, AUTH);
  await openSettings();
  await choose('theme', 'dark');

  page.once('dialog', (dialog) => dialog.dismiss());
  await page.click('[data-testid=reset-progress]');
  assert.equal((await page.textContent('[data-testid=reset-status]')).trim(), '');
  await page.click('[data-testid=nav-home]');
  await enterChapter(page);
  assert.deepEqual(await chain(page), [AUTH]);

  await openSettings();
  page.once('dialog', (dialog) => dialog.accept());
  await page.click('[data-testid=reset-progress]');
  assert.equal(await page.textContent('[data-testid=reset-status]'), 'İlerleme sıfırlandı.');
  await reloadHome();
  assert.equal((await page.textContent('[data-testid=continue]')).trim(), 'İlk bölümle başla');
  await enterChapter(page);
  assert.deepEqual(await chain(page), []);
  assert.equal((await screen(page)).score, 'Puan: 0');
  assert.equal(await root('data-theme'), 'dark');
});

test('text colours keep a 4.5:1 contrast in both themes', async () => {
  const pairs = [
    ['--text', '--bg'], ['--text', '--surface'], ['--text', '--panel'],
    ['--muted', '--bg'], ['--muted', '--surface'], ['--muted', '--panel'],
    ['--hint', '--hint-bg'], ['--good', '--good-bg'], ['--good', '--good-surface'], ['--bad', '--bad-bg'],
    ['--wait', '--wait-bg'], ['--warn', '--bg'], ['--link', '--bg'], ['--on-accent', '--accent'],
  ];
  for (const theme of ['light', 'dark']) {
    const low = await page.evaluate(([theme, pairs]) => {
      document.documentElement.dataset.theme = theme;
      const style = getComputedStyle(document.documentElement);
      const luminance = (hex) => {
        const [r, g, b] = hex.trim().slice(1).match(/../g).map((c) => parseInt(c, 16) / 255)
          .map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
        return 0.2126 * r + 0.7152 * g + 0.0722 * b;
      };
      return pairs
        .map(([fg, bg]) => {
          const [a, b] = [luminance(style.getPropertyValue(fg)), luminance(style.getPropertyValue(bg))];
          return [fg, bg, (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05)];
        })
        .filter(([, , ratio]) => ratio < 4.5);
    }, [theme, pairs]);
    assert.deepEqual(low, [], `${theme}: pairs below 4.5:1`);
  }
});
