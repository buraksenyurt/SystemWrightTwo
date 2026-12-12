// Spike evidence: every operation of F02, F03 and F06 done with the
// keyboard only, with the chain after the entry point asserted after each.
// Run: npm install && npx playwright install chromium && node verify.mjs
import { chromium } from 'playwright';
import { pathToFileURL } from 'node:url';
import { resolve } from 'node:path';
import assert from 'node:assert/strict';

const RL = 'ip-rate-limiter', AUTH = 'authentication', ROUTE = 'route-to-ticket-service', CACHE = 'shared-response-cache';
const browser = await chromium.launch();
const page = await browser.newPage();
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));
await page.goto(pathToFileURL(resolve('index.html')).href);
await page.waitForFunction(() => window.workspace);
await page.waitForTimeout(50);
await page.evaluate(() => window.events.splice(0));

const read = () => page.evaluate(() => {
  const node = Blockly.getFocusManager().getFocusedNode();
  const events = window.events.splice(0);
  return {
    chain: window.chain(),
    loose: window.looseBlocks(),
    focus: node?.type ? `${node.isInFlyout ? 'flyout' : 'ws'}:${node.type}` : String(node?.constructor?.name),
    groups: [...new Set(events.map((e) => e.group))].length,
    events: events.map((e) => e.type + (e.reason ? `(${e.reason})` : '')),
    tooltip: document.querySelector('.blocklyTooltipDiv')?.textContent ?? '',
    tooltipShown: getComputedStyle(document.querySelector('.blocklyTooltipDiv') ?? document.body).display !== 'none',
  };
});

// Press `key` until focus is on `target` (keyboard only; the test just reads focus).
async function navigateTo(target, key, max = 8) {
  for (let i = 0; i < max; i++) {
    if ((await read()).focus === target) return [];
    await page.keyboard.press(key);
    await page.waitForTimeout(40);
  }
  return [];
}

let failures = 0;
async function step(name, keys, check) {
  for (const key of keys) { await page.keyboard.press(key); await page.waitForTimeout(40); }
  await page.waitForTimeout(40);
  const s = await read();
  try {
    check(s);
    console.log(`PASS  ${name.padEnd(52)} [${keys.join(' ')}] chain=${s.chain.join(' > ') || '-'} groups=${s.groups}`);
  } catch (error) {
    failures++;
    console.log(`FAIL  ${name.padEnd(52)} [${keys.join(' ')}] chain=${s.chain.join(' > ') || '-'} loose=${s.loose} focus=${s.focus} events=${s.events}`);
    console.log('      ' + error.message.split('\n')[0]);
  }
  return s;
}

// F02: palette block's responsibility, read without the mouse.
await step('Tab reaches the palette', ['Tab'], (s) => assert.equal(s.focus, `flyout:${RL}`));
await step('Ctrl+J shows the block description', ['Control+j'], (s) => {
  assert.ok(s.tooltipShown, 'tooltip visible');
  assert.match(s.tooltip, /kotayı denetler/);
});
await step('Escape closes the tooltip (focus leaves the palette)', ['Escape'],
  (s) => assert.ok(!s.focus.startsWith('flyout'), s.focus));

// F03 add: pick from palette, place, finish = one completed edit.
await step('1. add Authentication under the entry', ['t', 'ArrowDown', 'Enter', 'ArrowDown', 'Enter'],
  (s) => assert.deepEqual(s.chain, [AUTH]));
await step('2. add IP Rate Limiter after it', ['t', 'ArrowUp', 'Enter', 'ArrowDown', 'ArrowDown', 'ArrowDown', 'Enter'],
  (s) => assert.deepEqual(s.chain, [AUTH, RL]));
// F03 reorder: move a placed block with M + arrows + Enter.
await step('3. move IP Rate Limiter to the front', ['m', 'ArrowUp', 'Enter'],
  (s) => assert.deepEqual(s.chain, [RL, AUTH]));
await step('4. add Shared Response Cache at the end', ['t', 'ArrowDown', 'ArrowDown', 'ArrowDown', 'Enter', 'ArrowDown', 'Enter'],
  (s) => assert.deepEqual(s.chain, [RL, AUTH, CACHE]));
// F03 remove: Delete on the focused block.
await step('5. remove it with Delete', ['Delete'],
  (s) => { assert.deepEqual(s.chain, [RL, AUTH]); assert.equal(s.groups, 1); });
// Arrows cycle through attach points: unattached, front, middle, end.
await step('6. add Route to Ticket Service at the end', ['t', 'ArrowUp', 'Enter', 'ArrowDown', 'ArrowDown', 'ArrowDown', 'ArrowDown', 'Enter'],
  (s) => assert.deepEqual(s.chain, [RL, AUTH, ROUTE]));

// F06 undo / redo.
await step('Ctrl+Z undoes the last edit', ['Control+z'], (s) => assert.deepEqual(s.chain, [RL, AUTH]));
await step('Ctrl+Y redoes it', ['Control+y'], (s) => assert.deepEqual(s.chain, [RL, AUTH, ROUTE]));

// Cancelled edits produce nothing (F03).
await step('Escape during a move changes nothing', ['m', 'ArrowDown', 'Escape'],
  (s) => { assert.deepEqual(s.chain, [RL, AUTH, ROUTE]); });
await step('Escape on a new block discards it', ['t', 'Enter', 'ArrowDown', 'Escape'],
  (s) => { assert.deepEqual(s.chain, [RL, AUTH, ROUTE]); assert.deepEqual(s.loose, []); });

// Limits the editor enforces on its own.
await page.keyboard.press('t'); await navigateTo(`flyout:${AUTH}`, 'ArrowUp');
await step('maxInstances: a used palette block cannot be picked again', ['Enter'], (s) => {
  assert.deepEqual(s.loose, []);
  assert.equal(s.groups, 0);
});
await page.keyboard.press('Escape');
await page.keyboard.press('w'); await navigateTo(`ws:${AUTH}`, 'ArrowDown');
await step('Deleting a middle block heals the chain', ['Delete'],
  (s) => assert.deepEqual(s.chain, [RL, ROUTE]));
await page.keyboard.press('w'); await navigateTo('ws:entry', 'ArrowUp');
await step('The fixed entry point cannot be deleted', ['Delete'],
  (s) => assert.deepEqual(s.chain, [RL, ROUTE]));
await step('The fixed entry point cannot be moved', ['m', 'ArrowDown', 'Enter'],
  (s) => { assert.deepEqual(s.chain, [RL, ROUTE]); assert.equal(s.groups, 0); });

console.log(errors.length ? `page errors: ${errors}` : 'no page errors');
console.log(failures ? `${failures} step(s) failed` : 'all steps passed');
await browser.close();
process.exit(failures ? 1 : 0);
