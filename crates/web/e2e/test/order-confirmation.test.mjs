// The second chapter, "Sipariş onayı": choosing it from the chapter list,
// solving it, and what a mistake there costs. Its rules and scores are
// checked on the core by scenarios/order-confirmation.checks.json.

import { test, before, after, beforeEach, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { AUTH, chain, chooseChapter, launch, mouse, openApp, screen, serveDist } from './app.mjs';

const PAY = 'charge-payment';
const QUEUE = 'message-queue';
const RETRY = 'retry';
const EMAIL = 'send-confirmation-email';
const INVOICE = 'generate-invoice';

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

const title = (page) => page.textContent('[data-testid=chapter-title]');

test('the second chapter is chosen from the list and solved', async () => {
  assert.equal(await title(page), 'Bilet satışında açılış trafiği');
  assert.deepEqual(await chooseChapter(page, 1), [], 'no confirmation before any move');
  assert.equal(await title(page), 'Sipariş onayı');
  assert.match(await page.textContent('[data-testid=case-panel]'), /Kullanıcının beklemesi gerekmeyen her iş/);

  const totals = [];
  for (const id of [PAY, QUEUE, RETRY, EMAIL, INVOICE]) {
    await mouse.append(page, id);
    totals.push((await screen(page)).score);
  }
  assert.deepEqual(await chain(page), [PAY, QUEUE, RETRY, EMAIL, INVOICE]);
  // Each before-rule is judged once both of its blocks are in the flow.
  assert.deepEqual(totals, ['Puan: 10', 'Puan: 30', 'Puan: 50', 'Puan: 70', 'Puan: 90']);
  const shown = await screen(page);
  assert.equal(shown.complete, true);
  assert.equal(shown.summary.length, 10);
  assert.deepEqual(shown.summary[8], [
    'Ödeme çağrısı hiçbir koşulda otomatik olarak tekrarlanmayacak.',
    'Sağlandı',
    'Yeniden deneme yalnızca kuyruğun arkasındaki işlere uygulanıyor; tahsilat tekrarlanmıyor.',
  ]);
});

test('retrying in front of the payment is explained and costs points', async () => {
  await chooseChapter(page, 1);
  for (const id of [PAY, QUEUE, RETRY]) await mouse.append(page, id);
  await mouse.toFront(page, RETRY);
  const shown = await screen(page);
  assert.deepEqual(await chain(page), [RETRY, PAY, QUEUE]);
  assert.equal(shown.moveScore, 'Puan farkı: −25 · Toplam: 25');
  assert.deepEqual(shown.changes, [{
    state: 'Bozuldu',
    text: 'Yeniden deneme isteğin içinde; zaman aşımına uğrayan tahsilat tekrarlanıp karttan iki kez para çekilebilir.',
    points: '(−25)',
  }]);
});

test('switching chapters asks nothing and keeps each attempt', async () => {
  await mouse.append(page, AUTH);
  const asked = await chooseChapter(page, 1);
  assert.deepEqual(asked, []);
  assert.equal(await title(page), 'Sipariş onayı');
  const shown = await screen(page);
  assert.deepEqual(await chain(page), []);
  assert.equal(shown.score, 'Puan: 0');
  assert.equal(shown.attempt, 'Deneme 1');

  // And back: the first chapter's attempt is where it was left.
  await chooseChapter(page, 0);
  assert.equal(await title(page), 'Bilet satışında açılış trafiği');
  assert.deepEqual(await chain(page), [AUTH]);
  assert.equal((await screen(page)).score, 'Puan: 10');
});
