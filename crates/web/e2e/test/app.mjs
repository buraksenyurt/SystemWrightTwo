// Shared helpers: serve the built app, open it in headless Chromium, and
// edit the design with the mouse or the keyboard the way a player does.
// The page is only read through what it shows (text, ARIA, Blockly's own
// API for block positions), never changed behind the player's back.

import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { extname, join, normalize, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

// `trunk build --release` in crates/web writes here.
const DIST = resolve(fileURLToPath(new URL('../../dist/', import.meta.url)));
const TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript',
  '.wasm': 'application/wasm',
  '.css': 'text/css',
};

export const RL = 'ip-rate-limiter';
export const AUTH = 'authentication';
export const ROUTE = 'route-to-ticket-service';
export const CACHE = 'shared-response-cache';

/** Serves `dist` on a free port; returns `{ url, close }`. */
export async function serveDist() {
  const server = createServer(async (req, res) => {
    let path = decodeURIComponent(new URL(req.url, 'http://x').pathname);
    if (path.endsWith('/')) path += 'index.html';
    const file = normalize(join(DIST, path));
    if (!file.startsWith(DIST)) return res.writeHead(403).end();
    try {
      const body = await readFile(file);
      res.writeHead(200, { 'content-type': TYPES[extname(file)] ?? 'application/octet-stream' }).end(body);
    } catch {
      res.writeHead(404).end();
    }
  }).listen(0, '127.0.0.1');
  await new Promise((done) => server.once('listening', done));
  return { url: `http://127.0.0.1:${server.address().port}/`, close: () => server.close() };
}

export async function launch() {
  return chromium.launch();
}

/**
 * Opens the app and waits until the editor is ready. The game must work
 * offline (it ships as a desktop app): any request that leaves the
 * app's own origin is blocked and reported as a problem. With `clock`,
 * the page gets Playwright's fake clock: time still flows, and
 * `page.clock.fastForward` jumps it ahead.
 */
export async function openApp(browser, url, { enter = true, clock = false } = {}) {
  const page = await browser.newPage({ viewport: { width: 1400, height: 900 } });
  if (clock) await page.clock.install();
  page.problems = [];
  page.on('pageerror', (error) => page.problems.push(error.message));
  page.on('console', (message) => message.type() === 'error' && page.problems.push(message.text()));
  await page.route('**/*', (route) => {
    const target = route.request().url();
    if (target.startsWith(url) || target.startsWith('data:')) return route.continue();
    page.problems.push(`network request outside the app: ${target}`);
    return route.abort();
  });
  await page.goto(url);
  if (enter) await enterChapter(page);
  else await page.waitForSelector('[data-testid=home]');
  return page;
}

/**
 * From the home screen, opens the chapter "Devam et" points at (the first
 * one in a fresh browser context) and waits until the editor is ready.
 */
export async function enterChapter(page) {
  await page.click('[data-testid=continue]');
  await page.waitForSelector('.blocklySvg');
  await page.waitForTimeout(200);
}

export const pause = (page, ms = 120) => page.waitForTimeout(ms);

/** Block ids after the entry point, front to back, as the editor shows them. */
export const chain = (page) =>
  page.evaluate(() => {
    const entry = Blockly.getMainWorkspace()
      .getTopBlocks(false)
      .find((block) => block.type.startsWith('entry:'));
    const ids = [];
    for (let block = entry.getNextBlock(); block; block = block.getNextBlock()) ids.push(block.type.slice('block:'.length));
    return ids;
  });

/** Every zone's chain: zone id to block ids, front to back. */
export const chains = (page) =>
  page.evaluate(() => {
    const out = {};
    for (const entry of Blockly.getMainWorkspace().getTopBlocks(true)) {
      if (!entry.type.startsWith('entry:')) continue;
      const ids = [];
      for (let block = entry.getNextBlock(); block; block = block.getNextBlock()) ids.push(block.type.slice('block:'.length));
      out[entry.type.slice('entry:'.length)] = ids;
    }
    return out;
  });

/** What the header and the feedback panel show. */
export const screen = (page) =>
  page.evaluate(() => {
    const text = (selector) => document.querySelector(selector)?.textContent.trim() ?? null;
    const lines = (selector) =>
      [...(document.querySelector(selector)?.querySelectorAll('li') ?? [])].map((li) => ({
        state: li.querySelector('.badge')?.textContent,
        text: li.querySelector('.rule-text')?.textContent,
        points: li.querySelector('.rule-points')?.textContent ?? null,
      }));
    return {
      score: text('[data-testid=score]'),
      attempt: text('[data-testid=attempt]'),
      headline: text('[data-testid=move-headline]'),
      moveScore: text('[data-testid=move-score]'),
      changes: lines('[data-testid=move-changes]'),
      waiting: lines('[data-testid=move-waiting]'),
      complete: !!document.querySelector('[data-testid=chapter-complete]'),
      summary: [...document.querySelectorAll('[data-testid=summary] tbody tr')].map((row) =>
        [...row.cells].map((cell) => cell.textContent.trim()),
      ),
      moves: document.querySelectorAll('[data-testid=latest-move], .earlier-moves li').length,
      notice: text('[data-testid=notice]'),
    };
  });

// ---- Mouse ----------------------------------------------------------------

// The block's own shape on screen (its SVG group also holds the blocks below).
const box = (page, where, type) =>
  page.evaluate(
    ([where, type]) => {
      const ws = Blockly.getMainWorkspace();
      const pool = where === 'palette' ? ws.getFlyout().getWorkspace().getTopBlocks(false) : ws.getAllBlocks(false);
      const r = pool.find((block) => block.type === type).pathObject.svgPath.getBoundingClientRect();
      return { x: r.left, y: r.top, h: r.height };
    },
    [where, type],
  );

async function drag(page, from, to) {
  // A press right after the previous release at the same spot is a double
  // click to Blockly, which does not start a drag.
  await pause(page, 400);
  await page.mouse.move(from.x + 12, from.y + 8);
  await page.mouse.down();
  await page.mouse.move(from.x + 50, from.y + 40, { steps: 5 });
  await page.mouse.move(to.x + 12, to.y + 8, { steps: 12 });
  await page.mouse.up();
  await pause(page);
}

// The chapter's only entry point (both chapters have a single chain).
const entryType = (page) =>
  page.evaluate(() =>
    Blockly.getMainWorkspace()
      .getTopBlocks(false)
      .find((block) => block.type.startsWith('entry:')).type,
  );

// Drop points: just under a block, or a little above the entry point's
// bottom edge so the block lands in front of the first one.
const under = (r) => ({ x: r.x, y: r.y + r.h - 4 });
const front = (r) => ({ x: r.x, y: r.y + r.h - 12 });

// Scrolls the workspace so a block is in view, as a player would before
// dropping something there; zones further down may start out of sight.
const reveal = (page, type) =>
  page.evaluate((type) => {
    const ws = Blockly.getMainWorkspace();
    ws.centerOnBlock(ws.getAllBlocks(false).find((block) => block.type === type).id);
  }, type);

// Scrolls the palette with the wheel until a block is fully visible; a long
// palette does not fit in the editor's height.
async function paletteBlock(page, id) {
  const flyout = await page.evaluate(() => {
    const r = document.querySelector('.blocklyFlyout').getBoundingClientRect();
    return { x: r.left + r.width / 2, top: r.top, bottom: r.bottom };
  });
  for (let i = 0; i < 10; i++) {
    const r = await box(page, 'palette', `block:${id}`);
    const below = r.y + r.h - flyout.bottom;
    const above = flyout.top - r.y;
    if (below <= 0 && above <= 0) return r;
    await page.mouse.move(flyout.x, flyout.top + 40);
    await page.mouse.wheel(0, below > 0 ? below + 20 : -(above + 20));
    await pause(page, 150);
  }
  throw new Error(`palette block ${id} cannot be scrolled into view`);
}

export const mouse = {
  /** Drags a palette block to the end of `zone`'s chain. */
  async placeIn(page, id, zone) {
    const from = await paletteBlock(page, id);
    const ids = (await chains(page))[zone];
    const target = ids.length ? `block:${ids.at(-1)}` : `entry:${zone}`;
    await reveal(page, target);
    await pause(page, 150);
    await drag(page, from, under(await box(page, 'workspace', target)));
  },
  /** Drags a palette block to the end of the chain. */
  async append(page, id) {
    const ids = await chain(page);
    const last = await box(page, 'workspace', ids.length ? `block:${ids.at(-1)}` : await entryType(page));
    await drag(page, await box(page, 'palette', `block:${id}`), under(last));
  },
  /** Drags a placed block to the front of the chain. */
  async toFront(page, id) {
    const entry = await box(page, 'workspace', await entryType(page));
    await drag(page, await box(page, 'workspace', `block:${id}`), front(entry));
  },
  /** Drags a placed block off the chain, which removes it. */
  async remove(page, id) {
    await drag(page, await box(page, 'workspace', `block:${id}`), { x: 1250, y: 450 });
  },
};

// ---- Keyboard ---------------------------------------------------------------

const focused = (page) =>
  page.evaluate(() => {
    const node = Blockly.getFocusManager().getFocusedNode();
    if (!node?.type) return null;
    return `${node.isInFlyout ? 'palette' : 'workspace'}:${node.type.replace(/^block:/, '')}`;
  });
const announced = (page) =>
  page.evaluate(() => document.getElementById('blocklyAriaAnnounce')?.textContent.trim() ?? '');

async function press(page, key) {
  await page.keyboard.press(key);
  await pause(page, 90);
}

async function focus(page, target) {
  for (const arrow of ['ArrowDown', 'ArrowUp']) {
    for (let i = 0; i < 8 && (await focused(page)) !== target; i++) await press(page, arrow);
    if ((await focused(page)) === target) return;
  }
  throw new Error(`keyboard cannot reach ${target}`);
}

// While moving, arrows cycle through targets; the screen reader announces
// each one. Stop at the announced target, as a screen reader user would.
async function aim(page, target) {
  const wanted = `Hedef: şunun arkası: ${target}`;
  for (let i = 0; i < 10 && !(await announced(page)).includes(wanted); i++) await press(page, 'ArrowDown');
  const last = await announced(page);
  if (!last.includes(wanted)) throw new Error(`no announced target "${target}"; last: "${last}"`);
}

/**
 * Opens a chapter from the library through the top bar. Returns the
 * dialogs asked on the way (none: attempts are saved); `accept` answers
 * them.
 */
export async function chooseChapter(page, index, { accept = true } = {}) {
  const asked = [];
  const answer = (dialog) => {
    asked.push(dialog.message());
    return accept ? dialog.accept() : dialog.dismiss();
  };
  page.on('dialog', answer);
  await page.click('[data-testid=nav-library]');
  await page.click(`[data-testid=chapter-card][data-index="${index}"]`);
  await page.waitForTimeout(300);
  page.off('dialog', answer);
  await page.waitForSelector('.blocklySvg');
  return asked;
}

export const keyboard = {
  /** Tab from the top of the page (top bar, header) until the palette has focus. */
  async enterEditor(page) {
    for (let i = 0; i < 40 && !(await focused(page))?.startsWith('palette:'); i++) await press(page, 'Tab');
  },
  /** T, the block, Enter, arrows to the target, Enter. */
  async place(page, id, after) {
    await press(page, 't');
    await focus(page, `palette:${id}`);
    await press(page, 'Enter');
    await aim(page, after);
    await press(page, 'Enter');
  },
  /** W, the block, M, arrows to the target, Enter. */
  async move(page, id, after) {
    await press(page, 'w');
    await focus(page, `workspace:${id}`);
    await press(page, 'm');
    await aim(page, after);
    await press(page, 'Enter');
  },
  /** W, the block, Delete. */
  async remove(page, id) {
    await press(page, 'w');
    await focus(page, `workspace:${id}`);
    await press(page, 'Delete');
  },
  undo: (page) => press(page, 'Control+z'),
};
