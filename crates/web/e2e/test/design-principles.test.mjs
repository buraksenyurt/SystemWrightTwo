// Chapters 3 to 5: layered architecture, the single responsibility and the
// dependency inversion principle. Blocks go into zones (layers, classes,
// modules); a block in the wrong zone breaks its rule. Each chapter is
// solved here, and one typical mistake is checked for its explanation.
// Scores and every mistake are also covered by scenarios/*.checks.json.

import { test, before, after, beforeEach, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { chains, chooseChapter, launch, mouse, openApp, screen, serveDist } from './app.mjs';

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

const zoneLabels = (page) =>
  page.evaluate(() =>
    Blockly.getMainWorkspace()
      .getTopBlocks(true)
      .filter((block) => block.type.startsWith('entry:'))
      .map((block) => block.inputList.flatMap((input) => input.fieldRow.map((field) => field.getText())).join(' / ')),
  );

/** Places `[block, zone]` pairs in order; returns the total after each. */
async function place(pairs) {
  const totals = [];
  for (const [block, zone] of pairs) {
    await mouse.placeIn(page, block, zone);
    totals.push((await screen(page)).score);
  }
  return totals;
}

const CHAPTERS = [
  {
    index: 2,
    title: 'Öğrenci indirimi ve katmanlar',
    zones: ['Sunum katmanı / Katman', 'İş katmanı / Katman', 'Veri erişim katmanı / Katman'],
    solution: [
      ['read-request', 'presentation'], ['format-response', 'presentation'],
      ['check-ticket-limit', 'business'], ['apply-student-discount', 'business'],
      ['load-cart', 'data-access'], ['save-order', 'data-access'],
    ],
    max: 60,
    mistake: {
      place: ['check-ticket-limit', 'presentation'],
      text: 'Bilet sınırı bir iş kuralı; iş katmanının dışında kalırsa geçen ayki gibi bir kanal eski sınırla çalışabilir.',
    },
  },
  {
    index: 3,
    title: 'Fatura sınıfını bölmek',
    zones: ['InvoiceCalculator / Sınıf', 'InvoicePdfRenderer / Sınıf', 'InvoiceRepository / Sınıf'],
    solution: [
      ['calculate-subtotal', 'calculator'], ['apply-vat', 'calculator'],
      ['render-page-layout', 'renderer'], ['add-company-logo', 'renderer'],
      ['save-invoice', 'repository'], ['find-invoices-by-month', 'repository'],
    ],
    max: 60,
    mistake: {
      place: ['find-invoices-by-month', 'calculator'],
      text: 'Raporu muhasebe kullanıyor ama sorguyu değiştiren veritabanı ekibi; bu metot başka bir sınıfta durursa o sınıfın ikinci bir değişme nedeni oluyor.',
    },
  },
  {
    index: 4,
    title: 'Ödeme sağlayıcısını değiştirmek',
    zones: ['Sipariş modülü / Modül', 'Ödeme altyapısı / Modül', 'Testler / Modül', 'Uygulama başlangıcı / Modül'],
    solution: [
      ['order-service', 'orders'], ['payment-gateway', 'orders'],
      ['novapay-adapter', 'payment-infrastructure'], ['fake-payment-gateway', 'tests'],
      ['dependency-wiring', 'startup'],
    ],
    max: 50,
    mistake: {
      place: ['payment-gateway', 'payment-infrastructure'],
      text: 'Arayüz sipariş modülünün dışında; sipariş modülü hâlâ o modüle bağımlı ve bağımlılık yönü tersine dönmedi.',
    },
  },
];

for (const chapter of CHAPTERS) {
  test(`"${chapter.title}" is solved by putting each block in its zone`, async () => {
    await chooseChapter(page, chapter.index);
    assert.equal(await page.textContent('[data-testid=chapter-title]'), chapter.title);
    assert.deepEqual(await zoneLabels(page), chapter.zones);
    const totals = await place(chapter.solution);
    assert.deepEqual(totals, chapter.solution.map((_, i) => `Puan: ${10 * (i + 1)}`));
    const expected = {};
    for (const [block, zone] of chapter.solution) (expected[zone] ??= []).push(block);
    assert.deepEqual(Object.fromEntries(Object.entries(await chains(page)).filter(([, ids]) => ids.length)), expected);
    const shown = await screen(page);
    assert.equal(shown.score, `Puan: ${chapter.max}`);
    assert.equal(shown.complete, true);
  });

  test(`"${chapter.title}": a block in the wrong zone is explained and costs points`, async () => {
    await chooseChapter(page, chapter.index);
    await place([chapter.mistake.place]);
    const shown = await screen(page);
    assert.equal(shown.score, 'Puan: -15');
    assert.deepEqual(shown.changes, [{ state: 'Bozuldu', text: chapter.mistake.text, points: '(−15)' }]);
    assert.equal(shown.complete, false);
  });
}
