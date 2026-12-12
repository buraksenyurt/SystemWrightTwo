// Drives the adapter in headless Chromium with the mouse and the keyboard
// and checks what it reports: one edit per finished change, none otherwise.
import { test, before, after, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { extname, join, normalize } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const ROOT = fileURLToPath(new URL('..', import.meta.url));
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.mjs': 'text/javascript' };
const RL = 'ip-rate-limiter', AUTH = 'authentication', ROUTE = 'route-to-ticket-service';
const MAIN = 'request-chain', ADMIN = 'admin-chain';

let server, browser, page, base;

before(async () => {
  // ES modules do not load from file:// URLs, so serve the package folder.
  server = createServer(async (req, res) => {
    const path = normalize(join(ROOT, decodeURIComponent(new URL(req.url, 'http://x').pathname)));
    if (!path.startsWith(ROOT)) return res.writeHead(403).end();
    try {
      res.writeHead(200, { 'content-type': TYPES[extname(path)] ?? 'application/octet-stream' }).end(await readFile(path));
    } catch {
      res.writeHead(404).end();
    }
  }).listen(0, '127.0.0.1');
  await new Promise((resolve) => server.once('listening', resolve));
  base = `http://127.0.0.1:${server.address().port}/test/harness.html`;
  browser = await chromium.launch();
});

after(async () => {
  await browser?.close();
  server?.close();
});

beforeEach(async () => {
  page = await browser.newPage({ viewport: { width: 1000, height: 700 } });
  const errors = [];
  page.on('pageerror', (error) => errors.push(error));
  page.errors = errors;
  await page.goto(base);
  await page.waitForFunction(() => window.editor);
});

const settle = () => page.waitForTimeout(80);
const edits = () => page.evaluate(() => window.edits.splice(0));
const chains = () => page.evaluate(() => {
  const ws = window.editor.workspace, out = {};
  for (const top of ws.getTopBlocks(true)) {
    if (!top.type.startsWith('entry:')) continue;
    const ids = [];
    for (let b = top.getNextBlock(); b; b = b.getNextBlock()) ids.push(b.type.slice('block:'.length));
    out[top.type.slice('entry:'.length)] = ids;
  }
  return out;
});
// Which palette blocks can still be picked, in palette order.
const available = () => page.evaluate(() =>
  window.editor.workspace.getFlyout().getWorkspace().getTopBlocks(true).map((b) => b.isEnabled()));
const looseBlocks = () => page.evaluate(() =>
  window.editor.workspace.getTopBlocks(false).filter((b) => !b.type.startsWith('entry:')).length);

// Screen rectangle of a block, in the flyout or on the workspace.
async function box(where, id) {
  return page.evaluate(([where, id]) => {
    const ws = window.editor.workspace;
    const pool = where === 'flyout' ? ws.getFlyout().getWorkspace().getTopBlocks(false) : ws.getAllBlocks(false);
    const type = id.startsWith('entry:') ? id : 'block:' + id;
    const block = pool.find((b) => b.type === type);
    // The block's own shape: its SVG group also contains the blocks below.
    const r = block.pathObject.svgPath.getBoundingClientRect();
    return { x: r.left, y: r.top, w: r.width, h: r.height };
  }, [where, id]);
}

// Drags by a point near the block's top-left corner and drops that corner at (x, y).
async function drag(from, to, { release = true } = {}) {
  // Blockly reads a press right after the previous release, at the same
  // spot, as a double click and does not start a drag.
  await page.waitForTimeout(400);
  await page.mouse.move(from.x + 12, from.y + 8);
  await page.mouse.down();
  await page.mouse.move(from.x + 40, from.y + 40, { steps: 5 });
  await page.mouse.move(to.x + 12, to.y + 8, { steps: 10 });
  if (release) await page.mouse.up();
  await settle();
}

// Point just under a block, where the next block snaps on.
const below = (r) => ({ x: r.x, y: r.y + r.h - 4 });

async function addByMouse(id, zone = 'entry:' + MAIN) {
  const chain = (await chains())[zone.slice('entry:'.length)];
  const last = chain.length ? await box('ws', chain.at(-1)) : await box('ws', zone);
  await drag(await box('flyout', id), below(last));
}

test('every block shows its name and its description', async () => {
  const text = await page.evaluate(() =>
    window.editor.workspace.getFlyout().getWorkspace().getTopBlocks(true).map((b) => b.toString()));
  assert.deepEqual(text, [
    'IP Rate Limiter İstemci IP’sine göre kotayı denetler.',
    'Authentication Kullanıcının kimliğini doğrular.',
    'Route to Ticket Service İsteği bilet servisine iletir.',
  ]);
  const tooltip = await page.evaluate(() => window.editor.workspace.getFlyout().getWorkspace().getTopBlocks(true)[0].tooltip);
  assert.equal(tooltip, 'İstemci IP’sine göre kotayı denetler.');
});

test('dropping a palette block on the chain reports exactly one edit', async () => {
  await addByMouse(RL);
  assert.deepEqual(await edits(), [{ block: RL, chains: { [MAIN]: [RL], [ADMIN]: [] } }]);
  await addByMouse(ROUTE);
  assert.deepEqual(await edits(), [{ block: ROUTE, chains: { [MAIN]: [RL, ROUTE], [ADMIN]: [] } }]);
  assert.deepEqual(page.errors, []);
});

test('dragging a middle block moves only that block, as one edit', async () => {
  await addByMouse(RL);
  await addByMouse(AUTH);
  await addByMouse(ROUTE);
  await edits();
  // Take Authentication out of the middle and drop it under Route. Picking
  // it up closes the gap, so Route moves up by Authentication's height.
  const auth = await box('ws', AUTH);
  const route = await box('ws', ROUTE);
  await drag(auth, below({ ...route, y: route.y - auth.h }));
  assert.deepEqual(await edits(), [{ block: AUTH, chains: { [MAIN]: [RL, ROUTE, AUTH], [ADMIN]: [] } }]);
});

test('the reported block is the one dragged, not the neighbour it pushes', async () => {
  await addByMouse(AUTH);
  await addByMouse(RL);
  await edits();
  // Drop Rate Limiter right under the entry point: Authentication moves down.
  // A little above the entry's bottom edge, so the drop snaps in front of
  // Authentication rather than back under it.
  const entry = await box('ws', 'entry:' + MAIN);
  await drag(await box('ws', RL), { x: entry.x, y: entry.y + entry.h - 12 });
  assert.deepEqual(await edits(), [{ block: RL, chains: { [MAIN]: [RL, AUTH], [ADMIN]: [] } }]);
});

test('dropping a block outside the chain removes it, as one edit', async () => {
  await addByMouse(RL);
  await addByMouse(AUTH);
  await edits();
  await drag(await box('ws', RL), { x: 600, y: 600 });
  assert.deepEqual(await edits(), [{ block: RL, chains: { [MAIN]: [AUTH], [ADMIN]: [] } }]);
  assert.equal(await looseBlocks(), 0);
  // The removed block can be picked from the palette again.
  assert.deepEqual(await available(), [true, false, true]);
});

test('cancelled drags and scrolling report nothing', async () => {
  await addByMouse(RL);
  await edits();
  // A palette block dropped on empty space, then back on the palette.
  await drag(await box('flyout', ROUTE), { x: 600, y: 600 });
  await drag(await box('flyout', AUTH), await box('flyout', ROUTE));
  // A placed block picked up and dropped back where it was.
  const rl = await box('ws', RL);
  await drag(rl, rl);
  // A drag cancelled with Escape (keyboard).
  await page.keyboard.press('Escape');
  // Scrolling the workspace with the wheel and by dragging the background.
  await page.mouse.move(700, 400);
  await page.mouse.wheel(0, 300);
  await drag({ x: 700, y: 500 }, { x: 600, y: 300 });
  await settle();
  assert.deepEqual(await edits(), []);
  assert.deepEqual(await chains(), { [MAIN]: [RL], [ADMIN]: [] });
  assert.equal(await looseBlocks(), 0);
});

test('a zone rejects blocks it does not accept', async () => {
  // The admin chain accepts only Authentication.
  await addByMouse(RL, 'entry:' + ADMIN);
  assert.deepEqual(await edits(), []);
  assert.deepEqual(await chains(), { [MAIN]: [], [ADMIN]: [] });
  await addByMouse(AUTH, 'entry:' + ADMIN);
  assert.deepEqual(await edits(), [{ block: AUTH, chains: { [MAIN]: [], [ADMIN]: [AUTH] } }]);
});

test('a block cannot be placed twice', async () => {
  await addByMouse(RL);
  await edits();
  assert.equal(await page.evaluate(() =>
    window.editor.workspace.getFlyout().getWorkspace().getTopBlocks(true)[0].isEnabled()), false);
  await addByMouse(RL);
  assert.deepEqual(await edits(), []);
  assert.deepEqual(await chains(), { [MAIN]: [RL], [ADMIN]: [] });
});

test('keyboard: add, delete and cancel are one edit or none', async () => {
  // Tab reaches the palette; Enter picks the block; an arrow chooses the
  // first attach point (under the entry point); Enter confirms.
  for (const key of ['Tab', 'Enter', 'ArrowDown', 'Enter']) { await page.keyboard.press(key); await settle(); }
  assert.deepEqual(await edits(), [{ block: RL, chains: { [MAIN]: [RL], [ADMIN]: [] } }]);
  for (const key of ['t', 'ArrowDown', 'Enter', 'Escape']) { await page.keyboard.press(key); await settle(); }
  assert.deepEqual(await edits(), []);
  await page.keyboard.press('w');
  for (let i = 0; i < 6 && (await page.evaluate(() => Blockly.getFocusManager().getFocusedNode()?.type)) !== 'block:' + RL; i++) {
    await page.keyboard.press('ArrowDown');
  }
  await page.keyboard.press('Delete');
  await settle();
  assert.deepEqual(await edits(), [{ block: RL, chains: { [MAIN]: [], [ADMIN]: [] } }]);
});

test('keyboard: a move reports the moved block', async () => {
  await page.evaluate((c) => window.editor.render(JSON.stringify(c)), { [MAIN]: [AUTH, RL], [ADMIN]: [] });
  await page.keyboard.press('Tab');
  await page.keyboard.press('w');
  for (let i = 0; i < 6 && (await page.evaluate(() => Blockly.getFocusManager().getFocusedNode()?.type)) !== 'block:' + RL; i++) {
    await page.keyboard.press('ArrowDown');
  }
  // M picks the block up; the first attach point upwards is in front of
  // Authentication; Enter drops it there.
  for (const key of ['m', 'ArrowUp', 'Enter']) { await page.keyboard.press(key); await settle(); }
  assert.deepEqual(await edits(), [{ block: RL, chains: { [MAIN]: [RL, AUTH], [ADMIN]: [] } }]);
});

test('Ctrl+Z asks the core to undo and changes nothing itself', async () => {
  await addByMouse(RL);
  await edits();
  await page.keyboard.press('Control+z');
  await settle();
  assert.equal(await page.evaluate(() => window.undos), 1);
  assert.deepEqual(await chains(), { [MAIN]: [RL], [ADMIN]: [] });
  assert.deepEqual(await edits(), []);
});

// What Blockly's live region last told the screen reader.
const announced = () => page.evaluate(() => document.getElementById('blocklyAriaAnnounce')?.textContent ?? '');
const focusedLabel = () => page.evaluate(() => document.activeElement?.getAttribute('aria-label') ?? '');

test('keyboard moves are announced in Turkish, target included', async () => {
  await page.keyboard.press('Tab');
  await settle();
  await page.keyboard.press('Enter');
  await settle();
  assert.match(await announced(), /Hedef: zincirin dışı; burada bırakılan blok çıkarılır\./);
  await page.keyboard.press('ArrowDown');
  await settle();
  assert.match(await announced(), /Hedef: şunun arkası: İstek zinciri, Sabit giriş noktası/);
  await page.keyboard.press('Escape');
  await settle();
  assert.doesNotMatch(await announced(), /Moving|Canceled/);
  assert.deepEqual(await edits(), []);
});

test('a used palette block says so to the screen reader', async () => {
  await addByMouse(RL);
  await page.keyboard.press('t');
  await settle();
  assert.match(await focusedLabel(), /^IP Rate Limiter, İstemci IP’sine göre kotayı denetler\., .*zaten kullanıldı/);
});

test('after Ctrl+Z the keyboard stays in the editor', async () => {
  for (const key of ['Tab', 'Enter', 'ArrowDown', 'Enter']) { await page.keyboard.press(key); await settle(); }
  await edits();
  // The core undoes and redraws; the focused block is gone.
  await page.evaluate(() => { window.editor.render(JSON.stringify({})); });
  await settle();
  const inside = await page.evaluate(() => document.getElementById('editor').contains(document.activeElement));
  assert.ok(inside, 'focus left the editor');
  // And the next keyboard edit still works.
  // Pick a block and press arrows until the announced target is the main
  // chain, as a screen reader user would.
  await page.keyboard.press('t');
  await page.keyboard.press('Enter');
  await settle();
  for (let i = 0; i < 6 && !/İstek zinciri/.test(await announced()); i++) {
    await page.keyboard.press('ArrowDown');
    await settle();
  }
  await page.keyboard.press('Enter');
  await settle();
  assert.equal((await edits()).length, 1);
});

test('zones stay one under the other as a chain grows, with their own label', async () => {
  const labels = await page.evaluate(() =>
    window.editor.workspace
      .getTopBlocks(true)
      .filter((b) => b.type.startsWith('entry:'))
      .map((b) => b.inputList.flatMap((input) => input.fieldRow.map((field) => field.getText())).join(' / ')),
  );
  assert.deepEqual(labels, ['İstek zinciri / Sabit giriş noktası', 'Yönetim zinciri / Ek zincir']);
  const gap = async () => {
    const ids = (await chains())[MAIN];
    const last = await box('ws', ids.length ? ids.at(-1) : 'entry:' + MAIN);
    return (await box('ws', 'entry:' + ADMIN)).y - (last.y + last.h);
  };
  const empty = await gap();
  assert.ok(empty > 0, `admin entry below the main chain (${empty})`);
  for (const id of [RL, ROUTE]) {
    await addByMouse(id);
    assert.equal(await gap(), empty, `same space after adding ${id}`);
  }
  await page.evaluate(() => window.editor.render(JSON.stringify({})));
  await settle();
  assert.equal(await gap(), empty, 'and after a redraw');
  await edits();
});

test('render shows a design without reporting an edit', async () => {
  await page.evaluate((c) => window.editor.render(JSON.stringify(c)), { [MAIN]: [ROUTE, RL], [ADMIN]: [AUTH] });
  await settle();
  assert.deepEqual(await chains(), { [MAIN]: [ROUTE, RL], [ADMIN]: [AUTH] });
  assert.deepEqual(await edits(), []);
  assert.deepEqual(await available(), [false, false, false]);
  // Laid out one under the other, not stacked on top of each other.
  const [entry, route, rl] = [await box('ws', 'entry:' + MAIN), await box('ws', ROUTE), await box('ws', RL)];
  assert.ok(entry.y < route.y && route.y < rl.y, JSON.stringify({ entry, route, rl }));
  // Editing after a render reports against the rendered design.
  await drag(await box('ws', RL), { x: 600, y: 600 });
  assert.deepEqual(await edits(), [{ block: RL, chains: { [MAIN]: [ROUTE], [ADMIN]: [AUTH] } }]);
  await page.evaluate(() => window.editor.render(JSON.stringify({})));
  await settle();
  assert.deepEqual(await chains(), { [MAIN]: [], [ADMIN]: [] });
  assert.deepEqual(await available(), [true, true, true]);
  assert.deepEqual(await edits(), []);
});

test('the editor follows the page theme', async () => {
  const theme = () => page.evaluate(() => window.editor.workspace.getTheme().name);
  const background = () =>
    page.evaluate(() => getComputedStyle(document.querySelector('.blocklySvg')).backgroundColor);
  const set = (value) =>
    page.evaluate((value) => {
      if (value) document.documentElement.dataset.theme = value;
      else delete document.documentElement.dataset.theme;
    }, value);

  await page.emulateMedia({ colorScheme: 'light' });
  await set('dark');
  await settle();
  assert.equal(await theme(), 'systemwright-dark');
  assert.equal(await background(), 'rgb(23, 24, 27)');
  await set('light');
  await settle();
  assert.equal(await theme(), 'classic');

  // No choice: follow the system, also when it changes.
  await set(null);
  await page.emulateMedia({ colorScheme: 'dark' });
  await settle();
  assert.equal(await theme(), 'systemwright-dark');
  await page.emulateMedia({ colorScheme: 'light' });
  await settle();
  assert.equal(await theme(), 'classic');
});

test('animate glides the robot moves in one by one without reporting edits', async () => {
  const slot = (zone, index) => ({ zone, index });
  const moves = [
    { type: 'place', block: ROUTE, to: slot(MAIN, 0) },
    { type: 'place', block: RL, to: slot(MAIN, 0) },
    { type: 'place', block: AUTH, to: slot(MAIN, 1) },
    { type: 'relocate', from: slot(MAIN, 1), to: slot(ADMIN, 0) },
    { type: 'remove', from: slot(MAIN, 0) },
  ];
  const result = await page.evaluate(async (moves) => {
    const steps = [];
    const read = () => {
      const out = {};
      for (const top of window.editor.workspace.getTopBlocks(true)) {
        if (!top.type.startsWith('entry:')) continue;
        out[top.type.slice(6)] = [];
        for (let b = top.getNextBlock(); b; b = b.getNextBlock()) out[top.type.slice(6)].push(b.type.slice(6));
      }
      return out;
    };
    const started = performance.now();
    await new Promise((done) =>
      window.editor.animate(JSON.stringify(moves), (index) => steps.push([index, read()]), done));
    return { steps, ms: performance.now() - started };
  }, moves);
  assert.deepEqual(result.steps, [
    [0, { [MAIN]: [ROUTE], [ADMIN]: [] }],
    [1, { [MAIN]: [RL, ROUTE], [ADMIN]: [] }],
    [2, { [MAIN]: [RL, AUTH, ROUTE], [ADMIN]: [] }],
    [3, { [MAIN]: [RL, ROUTE], [ADMIN]: [AUTH] }],
    [4, { [MAIN]: [ROUTE], [ADMIN]: [AUTH] }],
  ]);
  // Slow enough to follow: about a second per block.
  assert.ok(result.ms > 5 * 700 + 4 * 350 - 100, `${Math.round(result.ms)} ms`);
  await settle();
  assert.deepEqual(await edits(), []);
  assert.equal(await looseBlocks(), 0);
  // The robot's design is the one edits are reported against.
  await drag(await box('ws', ROUTE), { x: 600, y: 600 });
  assert.deepEqual(await edits(), [{ block: ROUTE, chains: { [MAIN]: [], [ADMIN]: [AUTH] } }]);
});
