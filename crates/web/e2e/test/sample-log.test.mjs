// The sample game log of PROJECT_OVERVIEW §5, played in the built web app
// with the mouse and again with the keyboard only. After every move the
// test checks the chain, the total, the move's score change and the
// feedback the player reads; the same log is checked on the core alone by
// crates/game-core/tests/ticket_launch.rs.

import { test, before, after, beforeEach, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import {
  AUTH, CACHE, RL, ROUTE, chain, keyboard, launch, mouse, openApp, screen, serveDist,
} from './app.mjs';

const ok = (text, points) => ({ state: 'Sağlandı', text, points });
const broken = (text, points) => ({ state: 'Bozuldu', text, points });
const waiting = (text) => ({ state: 'Bekliyor', text, points: null });

const K4_PENDING = 'Kota ile kimlik denetimi arasındaki sıra henüz değerlendirilemiyor.';
const K5_PENDING = 'Kimlik denetimi ile yönlendirme arasındaki sıra henüz değerlendirilemiyor.';

// One row per move of the sample log: how to play it, then what the player
// must see. Totals: 10, 5, 30, 25, 30, 50.
const SAMPLE_LOG = [
  {
    mouse: (page) => mouse.append(page, AUTH),
    keyboard: (page) => keyboard.place(page, AUTH, 'İstek zinciri'),
    chain: [AUTH],
    headline: 'Authentication eklendi',
    change: '+10', total: 10,
    changes: [ok('Hesaba özel bilgilere erişim için kimlik denetimini ekledin.', '(+10)')],
    waiting: [waiting(K4_PENDING), waiting(K5_PENDING)],
  },
  {
    mouse: (page) => mouse.append(page, RL),
    keyboard: (page) => keyboard.place(page, RL, 'Authentication'),
    chain: [AUTH, RL],
    headline: 'IP Rate Limiter eklendi',
    change: '−5', total: 5,
    changes: [
      ok('Kota denetimi eklendi.', '(+10)'),
      broken('Bu sırada kota dışı trafik hâlâ kimlik hizmetini meşgul ediyor.', '(−15)'),
    ],
    waiting: [],
  },
  {
    mouse: (page) => mouse.toFront(page, RL),
    keyboard: (page) => keyboard.move(page, RL, 'İstek zinciri'),
    chain: [RL, AUTH],
    headline: 'IP Rate Limiter taşındı',
    change: '+25', total: 30,
    changes: [ok('Kota dışı istekler artık kimlik hizmetine ulaşmadan eleniyor.', '(+25)')],
    waiting: [],
  },
  {
    mouse: (page) => mouse.append(page, CACHE),
    keyboard: (page) => keyboard.place(page, CACHE, 'Authentication'),
    chain: [RL, AUTH, CACHE],
    headline: 'Shared Response Cache eklendi',
    change: '−5', total: 25,
    changes: [{
      state: 'İhlal',
      text: 'Bu uç nokta kişiye özel yanıt veriyor. Ortak yanıt önbelleği vaka koşulunu ihlal ediyor.',
      points: '(−5)',
    }],
    waiting: [],
  },
  {
    mouse: (page) => mouse.remove(page, CACHE),
    keyboard: (page) => keyboard.remove(page, CACHE),
    chain: [RL, AUTH],
    headline: 'Shared Response Cache çıkarıldı',
    change: '+5', total: 30,
    changes: [{ state: 'Giderildi', text: 'Ortak önbelleği kaldırarak ihlali giderdin.', points: '(+5)' }],
    waiting: [],
  },
  {
    mouse: (page) => mouse.append(page, ROUTE),
    keyboard: (page) => keyboard.place(page, ROUTE, 'Authentication'),
    chain: [RL, AUTH, ROUTE],
    headline: 'Route to Ticket Service eklendi',
    change: '+20', total: 50,
    changes: [
      ok('Yönlendirmeyi ekledin.', '(+10)'),
      ok('Servise ulaşmadan önce kimlik denetimini sağladın.', '(+10)'),
    ],
    waiting: [],
  },
];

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
  // Keep a picture of a failure for the CI artifact.
  if (t.passed === false) {
    await mkdir('artifacts', { recursive: true });
    await page.screenshot({ path: `artifacts/${t.name.replace(/\W+/g, '-')}.png` });
  }
  await page.close();
  assert.deepEqual(page.problems, [], 'console errors');
});

async function playSampleLog(how) {
  for (const [index, step] of SAMPLE_LOG.entries()) {
    await step[how](page);
    const shown = await screen(page);
    const where = `move ${index + 1} (${step.headline})`;
    assert.deepEqual(await chain(page), step.chain, `${where}: chain`);
    assert.equal(shown.score, `Puan: ${step.total}`, `${where}: total`);
    assert.equal(shown.moves, index + 1, `${where}: one move per confirmed edit`);
    assert.equal(shown.headline, step.headline, `${where}: affected block`);
    assert.equal(shown.moveScore, `Puan farkı: ${step.change} · Toplam: ${step.total}`, where);
    assert.deepEqual(shown.changes, step.changes, `${where}: rule changes`);
    assert.deepEqual(shown.waiting, step.waiting, `${where}: waiting relations`);
    assert.equal(shown.complete, index === SAMPLE_LOG.length - 1, `${where}: completion`);
  }
}

test('the sample game log, played with the mouse', async () => {
  await playSampleLog('mouse');
  const { summary } = await screen(page);
  // F07: every rule of the chapter, paired with its case condition.
  assert.equal(summary.length, 8);
  assert.deepEqual(summary[3], [
    'Kotayı aşan istekler ağ geçidinde hemen reddedilecek ve kimlik hizmetine hiç ulaşmayacak.',
    'Sağlandı',
    'Kota dışı istekler artık kimlik hizmetine ulaşmadan eleniyor.',
  ]);
  assert.deepEqual(summary[7], ['Ağ geçidi seviyesinde yeniden deneme olmayacak.', 'Uyuldu', 'Retry kullanılmadı.']);
});

test('the sample game log, played with the keyboard only', async () => {
  await keyboard.enterEditor(page);
  await playSampleLog('keyboard');
});

test('undo and restart bring back the earlier design and score', async () => {
  await playSampleLog('mouse');
  // Button: back to move 5.
  await page.click('[data-testid=undo]');
  await page.waitForTimeout(150);
  let shown = await screen(page);
  assert.deepEqual(await chain(page), [RL, AUTH]);
  assert.equal(shown.score, 'Puan: 30');
  assert.equal(shown.moves, 5);
  assert.equal(shown.summary.length, 0);
  assert.equal(shown.notice, 'Son hamle geri alındı.');
  // Ctrl+Z in the editor: back to move 4.
  await page.mouse.click(1250, 450);
  await keyboard.undo(page);
  shown = await screen(page);
  assert.deepEqual(await chain(page), [RL, AUTH, CACHE]);
  assert.equal(shown.score, 'Puan: 25');
  // Restart: a new attempt with an empty design and zero score.
  page.once('dialog', (dialog) => dialog.accept());
  await page.click('[data-testid=restart]');
  await page.waitForTimeout(150);
  shown = await screen(page);
  assert.deepEqual(await chain(page), []);
  assert.equal(shown.score, 'Puan: 0');
  assert.equal(shown.attempt, 'Deneme 2');
  assert.equal(shown.moves, 0);
});

test('scrolling or hiding the case keeps the design and the score', async () => {
  await mouse.append(page, AUTH);
  await page.focus('[data-testid=case-panel]');
  await page.keyboard.press('PageDown');
  await page.click('[data-testid=toggle-case]');
  await page.click('[data-testid=toggle-case]');
  await page.mouse.move(1000, 300);
  await page.mouse.wheel(0, 400);
  await page.waitForTimeout(150);
  const shown = await screen(page);
  assert.deepEqual(await chain(page), [AUTH]);
  assert.equal(shown.score, 'Puan: 10');
  assert.equal(shown.moves, 1);
  const scrolled = await page.evaluate(() => document.querySelector('[data-testid=case-panel]').scrollTop);
  assert.ok(scrolled > 0, 'case panel kept its scroll position');
});

test('the case shows key terms in bold and hints highlighted, without markers', async () => {
  const panel = '[data-testid=case-panel]';
  const terms = await page.$$eval(`${panel} strong.term`, (nodes) => nodes.map((node) => node.textContent));
  const hints = await page.$$eval(`${panel} [data-emphasis=hint].hint`, (nodes) => nodes.map((node) => node.textContent));
  assert.ok(terms.includes('dakikalık bir kota'));
  assert.ok(hints.includes('hemen reddedilecek'));
  const text = await page.textContent(panel);
  assert.ok(!text.includes('**') && !text.includes('=='), 'markers are not shown');
});

test('the header always shows whether the case is solved', async () => {
  const status = () => page.textContent('[data-testid=chapter-status]');
  const max = async () => (await page.textContent('[data-testid=max-score]')).trim();
  // Conditions are counted by kind: three blocks, two orders.
  assert.equal(await status(), 'Bileşen 0/3 · Sıra 0/2');
  assert.equal(await max(), '/ 50');

  await mouse.append(page, AUTH);
  await mouse.append(page, CACHE);
  assert.equal(await status(), 'Bileşen 1/3 · Sıra 0/2 · 1 ihlal');

  await mouse.remove(page, CACHE);
  await mouse.append(page, RL);
  assert.equal(await status(), 'Bileşen 2/3 · Sıra 0/2');
  // Reordering meets an order condition without a new block.
  await mouse.toFront(page, RL);
  assert.equal(await status(), 'Bileşen 2/3 · Sıra 1/2');
  await mouse.append(page, ROUTE);
  assert.deepEqual(await chain(page), [RL, AUTH, ROUTE]);
  assert.equal(await status(), '✓ Vaka çözüldü');
  assert.ok(await page.$eval('[data-testid=chapter-status]', (el) => el.classList.contains('solved')));
  assert.equal((await screen(page)).score, 'Puan: 50');
});
