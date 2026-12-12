// Blockly editor for System Wright II.
//
// Blockly draws the blocks and handles mouse and keyboard editing. This
// adapter turns each *finished* edit into one report for the game core
// (F03): it waits until no drag or keyboard move is in progress, reads the
// chain after every zone's entry point, and reports it if it changed. The
// core works out the move from the old and new chains (`Design::move_to`)
// and, if it rejects the result, calls `render` to put its own design back.
//
// Expects the global `Blockly` (blockly.min.js) and its Turkish messages
// (msg/tr.js) to be loaded first.
//
// Everything lives in this one file: wasm-bindgen copies only the module
// the Rust side imports, not the files that module imports.

// Turkish texts Blockly's own Turkish translation (msg/tr.js) still has in
// English: mostly what the keyboard navigation and the screen reader say.
// Player-facing, so Turkish (CONTRIBUTING.md). In the move announcements %1
// is a stack size (empty for one block) and %2 the label of the block next
// to the target, which ends with the block's description; so it comes last.
const MESSAGES_TR = {
  ANNOUNCE_MOVE_AFTER: '%1 Hedef: şunun arkası: %2',
  ANNOUNCE_MOVE_BEFORE: '%1 Hedef: şunun önü: %2',
  ANNOUNCE_MOVE_INSIDE: '%1 Hedef: şunun içi: %2',
  ANNOUNCE_MOVE_AROUND: '%1 Hedef: şunun çevresi: %2',
  ANNOUNCE_MOVE_TO: '%1 Hedef: %2',
  ANNOUNCE_MOVE_OF: '%1, %2',
  // A block left outside every chain is removed (see adapter.js).
  ANNOUNCE_MOVE_WORKSPACE: '%1 Hedef: zincirin dışı; burada bırakılan blok çıkarılır.',
  ANNOUNCE_MOVE_CANCELED: 'Taşıma iptal edildi.',
  ANNOUNCE_CANT_SCROLL_FURTHER: 'Daha fazla kaydırılamıyor.',
  ANNOUNCE_SCROLLED_DOWN: 'Aşağı kaydırıldı.',
  ANNOUNCE_SCROLLED_LEFT: 'Sola kaydırıldı.',
  ANNOUNCE_SCROLLED_RIGHT: 'Sağa kaydırıldı.',
  ANNOUNCE_SCROLLED_UP: 'Yukarı kaydırıldı.',
  BLOCK_LABEL_BEGIN_PREFIX: '%1 başlangıcı',
  BLOCK_LABEL_BEGIN_STACK: 'Zincir başı',
  BLOCK_LABEL_DISABLED: 'zaten kullanıldı',
  BLOCK_LABEL_STACK_BLOCKS: '%1 bloktan oluşan yığın',
  BLOCK_LABEL_STATEMENT: 'blok',
  DELETE_KEY: 'Delete',
  KEYBOARD_NAV_BLOCK_NAVIGATION_HINT: 'Bloğun içinde gezinmek için %1 kullanın.',
  KEYBOARD_NAV_FLYOUT_LABEL_HINT: 'Bir bloğa gitmek için ok tuşlarını kullanın.',
  KEYBOARD_NAV_WORKSPACE_NAVIGATION_HINT: 'Gezinmek için ok tuşlarını kullanın.',
  SCREENREADER_HINT: 'Gezinmek için ok tuşlarını kullanın. Ekran okuyucu modunu açıp kapatmak için %1.',
  SCREENREADER_MODE_DISABLED: 'Ekran okuyucu modu kapalı; açmak için %1.',
  SCREENREADER_MODE_ENABLED: 'Ekran okuyucu modu açık; kapatmak için %1.',
  SHORTCUTS_PERFORM_ACTION: 'Seç veya onayla',
  SHORTCUTS_SHOW_TOOLTIP: 'Açıklamayı göster',
  SHORTCUTS_TOGGLE_SCREENREADER_MODE: 'Ekran okuyucu modunu aç/kapat',
  SHORTCUTS_SCROLL_DOWN: 'Aşağı kaydır',
  SHORTCUTS_SCROLL_LEFT: 'Sola kaydır',
  SHORTCUTS_SCROLL_RIGHT: 'Sağa kaydır',
  SHORTCUTS_SCROLL_UP: 'Yukarı kaydır',
  WORKSPACE_CONTENTS_BLOCKS_MANY: 'Çalışma alanında %1 blok yığını%2 var.',
  WORKSPACE_CONTENTS_BLOCKS_ONE: 'Çalışma alanında bir blok yığını%2 var.',
  WORKSPACE_CONTENTS_BLOCKS_ZERO: 'Çalışma alanında blok%2 yok.',
  WORKSPACE_LABEL_1_STACK: '1 blok yığını',
  WORKSPACE_LABEL_FLYOUT_WORKSPACE: 'Palet: %1 blok',
  WORKSPACE_LABEL_MANY_STACKS: '%1 blok yığını',
  WORKSPACE_LABEL_PLAIN: 'Tasarım çalışma alanı.',
  WORKSPACE_ROLEDESCRIPTION: 'çalışma alanı',
};

const BLOCK_PREFIX = 'block:';
const ENTRY_PREFIX = 'entry:';
const ENTRY_X = 24;
const ENTRY_Y = 24;
// Space between one zone's chain and the next zone's entry point.
const ZONE_MARGIN = 48;
// The robot: how long one block glides, and the pause after it, in
// milliseconds. Slow enough to follow, quick enough not to bore.
const GLIDE_MS = 700;
const STEP_PAUSE_MS = 350;
// Event group of the adapter's own changes. They still fire, because the
// palette re-checks block limits on workspace events, but are not edits.
const INTERNAL = 'systemwright-internal';

let patched = false;

// Editing features the game has no use for, or that would edit several
// blocks at once (the core plays one block per move). Undo/redo go to the
// core instead, so Blockly's own stack is turned off as well.
const REMOVED_SHORTCUTS = ['copy', 'cut', 'paste', 'duplicate', 'undo', 'redo', 'disconnect', 'start_move_stack'];
const REMOVED_MENU_ITEMS = [
  'blockDuplicate', 'blockComment', 'blockInline', 'blockCollapseExpand', 'blockDisable', 'blockHelp',
  'collapseWorkspace', 'expandWorkspace', 'undoWorkspace', 'redoWorkspace', 'workspaceDelete', 'commentCreate',
];

function patchBlocklyOnce() {
  if (patched) return;
  patched = true;
  Object.assign(Blockly.Msg, MESSAGES_TR);
  // Dragging a block out of a chain takes only that block and closes the
  // gap ("heals" the stack), with the mouse as with the keyboard. Blockly
  // only does that with Ctrl/Cmd held; otherwise it drags every block below.
  Blockly.dragging.BlockDragStrategy.prototype.shouldHealStack = function () {
    return !!this.block.previousConnection;
  };
  for (const id of REMOVED_SHORTCUTS) {
    if (Blockly.ShortcutRegistry.registry.getRegistry()[id]) Blockly.ShortcutRegistry.registry.unregister(id);
  }
  for (const id of REMOVED_MENU_ITEMS) {
    if (Blockly.ContextMenuRegistry.registry.getItem(id)) Blockly.ContextMenuRegistry.registry.unregister(id);
  }
}

const UNDO_SHORTCUT = 'systemwright_undo';

// Shortcuts are global in Blockly; the latest mounted editor owns this one.
function registerUndo(workspace, onUndo) {
  const registry = Blockly.ShortcutRegistry.registry;
  if (registry.getRegistry()[UNDO_SHORTCUT]) registry.unregister(UNDO_SHORTCUT);
  if (!onUndo) return;
  const { Z } = Blockly.utils.KeyCodes;
  const { Control, Meta } = Blockly.ShortcutRegistry.modifierKeys;
  registry.register({
    name: UNDO_SHORTCUT,
    preconditionFn: (ws) => ws === workspace && !ws.isDragging(),
    callback: (ws, event) => {
      event.preventDefault();
      onUndo();
      return true;
    },
    keyCodes: [registry.createSerializedKey(Z, [Control]), registry.createSerializedKey(Z, [Meta])],
  });
}

const blockType = (id) => BLOCK_PREFIX + id;
const entryType = (zone) => ENTRY_PREFIX + zone;
const blockIdOf = (type) => (type?.startsWith(BLOCK_PREFIX) ? type.slice(BLOCK_PREFIX.length) : null);

function defineBlocks(config) {
  const label = (text, cls) => ({ type: 'field_label', text, class: cls });
  Blockly.defineBlocksWithJsonArray([
    ...config.blocks.map((block) => ({
      type: blockType(block.id),
      message0: '%1',
      args0: [label(block.name, 'sw-block-name')],
      message1: '%1',
      args1: [label(block.description, 'sw-block-description')],
      previousStatement: null,
      nextStatement: null,
      tooltip: block.description,
      colour: 210,
    })),
    ...config.zones.map((zone) => ({
      type: entryType(zone.id),
      message0: '%1',
      args0: [label(zone.name, 'sw-block-name')],
      message1: '%1',
      args1: [label(zone.description ?? 'Sabit giriş noktası', 'sw-block-description')],
      nextStatement: null,
      tooltip: zone.description
        ? `${zone.name} (${zone.description}): bloklar bunun altına eklenir.`
        : `${zone.name}: istekler buradan girer; zincir bunun altına kurulur.`,
      colour: 30,
    })),
  ]);
}

// Only connections into a zone's chain are allowed, and only for blocks the
// zone accepts. That also forbids building loose stacks away from a chain.
function zoneChecker(zones) {
  const accepts = new Map(zones.map((zone) => [zone.id, zone.accepts ? new Set(zone.accepts) : null]));
  const zoneOf = (connection) => {
    const root = connection.getSourceBlock().getRootBlock();
    return root.type.startsWith(ENTRY_PREFIX) ? root.type.slice(ENTRY_PREFIX.length) : null;
  };
  return class ZoneChecker extends Blockly.ConnectionChecker {
    doTypeChecks(a, b) {
      if (!super.doTypeChecks(a, b)) return false;
      for (const [own, other] of [[a, b], [b, a]]) {
        const zone = zoneOf(other);
        const block = blockIdOf(own.getSourceBlock().type);
        if (zone && block && own.getSourceBlock().getRootBlock() !== other.getSourceBlock().getRootBlock()) {
          const accepted = accepts.get(zone);
          return accepted === null || accepted.has(block);
        }
      }
      return false;
    }
  };
}

/** Whether the page shows its dark theme (see `style.css`). */
function isDark() {
  const chosen = document.documentElement.dataset.theme;
  if (chosen) return chosen === 'dark';
  return window.matchMedia('(prefers-color-scheme: dark)').matches;
}

let dark = null;

/** Blockly's classic theme on the dark page colours; blocks keep their hues. */
function darkTheme() {
  dark ??= Blockly.Theme.defineTheme('systemwright-dark', {
    base: Blockly.Themes.Classic,
    componentStyles: {
      workspaceBackgroundColour: '#17181b',
      toolboxBackgroundColour: '#222429',
      flyoutBackgroundColour: '#222429',
      flyoutOpacity: 1,
      scrollbarColour: '#5a5e66',
      insertionMarkerColour: '#ffffff',
      insertionMarkerOpacity: 0.3,
      cursorColour: '#8ab4f8',
    },
  });
  return dark;
}

/**
 * Mounts the editor in `element`.
 *
 * `config` is JSON: `{ blocks: [{ id, name, description, max_instances }],
 * zones: [{ id, name, description, accepts }], media }`. Optional: a
 * zone's `description`, shown under its name (default: a fixed entry
 * point), and `media`, where Blockly's cursors and sprites are
 * (`blockly-media/` by default). After each finished edit `onEdit` gets
 * JSON `{ block, chains }`: the block the player last moved (a hint, may be
 * null) and every zone's chain of block ids. `Ctrl+Z` (`Cmd+Z`) in the
 * editor calls `onUndo`: undo belongs to the core, which then redraws.
 * The editor follows the page's light or dark theme by itself. `animate`
 * plays the robot's moves, gliding one block at a time.
 */
export function mountEditor(element, config, onEdit, onUndo) {
  config = JSON.parse(config);
  patchBlocklyOnce();
  defineBlocks(config);

  const workspace = Blockly.inject(element, {
    toolbox: {
      kind: 'flyoutToolbox',
      contents: config.blocks.map((block) => ({ kind: 'block', type: blockType(block.id) })),
    },
    maxInstances: Object.fromEntries(
      config.blocks.filter((block) => block.max_instances != null).map((block) => [blockType(block.id), block.max_instances]),
    ),
    plugins: { connectionChecker: zoneChecker(config.zones) },
    trashcan: false,
    sounds: false,
    // Local copies (Trunk puts them next to the page): the game must work
    // offline, and Blockly's default is a URL on the internet.
    media: config.media ?? 'blockly-media/',
    comments: false,
    disable: false,
    collapse: false,
    move: { scrollbars: true, drag: true, wheel: true },
  });
  workspace.MAX_UNDO = 0;
  registerUndo(workspace, onUndo);

  const entries = new Map();
  config.zones.forEach((zone) => {
    const entry = workspace.newBlock(entryType(zone.id), entryType(zone.id));
    entry.setDeletable(false);
    entry.setMovable(false);
    entry.setEditable(false);
    entry.initSvg();
    entry.render();
    entries.set(zone.id, entry);
  });

  const readChains = () => {
    const chains = {};
    for (const [zone, entry] of entries) {
      chains[zone] = [];
      for (let block = entry.getNextBlock(); block; block = block.getNextBlock()) {
        chains[zone].push(blockIdOf(block.type));
      }
    }
    return chains;
  };

  let shown = JSON.stringify(readChains());
  // The block the player is editing. A drag names it at its start; other
  // blocks that shift around it (a neighbour pushed down) must not replace it.
  let hint = null;
  let dragged = false;
  let pending = false;

  const internally = (change) => {
    const group = Blockly.Events.getGroup();
    Blockly.Events.setGroup(INTERNAL);
    try {
      return change();
    } finally {
      Blockly.Events.setGroup(group);
    }
  };

  const busy = () => workspace.isDragging() || Blockly.KeyboardMover.mover.isMoving();

  // Zones one under the other, each starting below the previous chain, so
  // a growing chain never runs into the next zone.
  const layoutZones = () =>
    internally(() => {
      // Blockly renders in batches; measure the chains as they now are.
      Blockly.renderManagement.triggerQueuedRenders(workspace);
      let y = ENTRY_Y;
      for (const entry of entries.values()) {
        const at = entry.getRelativeToSurfaceXY();
        if (at.x !== ENTRY_X || at.y !== y) entry.moveBy(ENTRY_X - at.x, y - at.y);
        y += entry.getHeightWidth().height + ZONE_MARGIN;
      }
    });
  layoutZones();

  // Blocks left outside every chain: a block dropped on empty space.
  const removeLooseBlocks = () => {
    const loose = workspace.getTopBlocks(false).filter((block) => !block.type.startsWith(ENTRY_PREFIX));
    if (loose.length > 0) internally(() => loose.forEach((block) => block.dispose(false)));
  };

  const settle = () => {
    pending = false;
    if (busy()) return;
    removeLooseBlocks();
    layoutZones();
    const now = JSON.stringify(readChains());
    if (now === shown) {
      // A cancelled or no-op edit: forget whom it was about.
      hint = null;
      dragged = false;
      return;
    }
    shown = now;
    const block = hint;
    hint = null;
    dragged = false;
    onEdit(JSON.stringify({ block, chains: JSON.parse(now) }));
  };

  const listener = (event) => {
    if (event.group === INTERNAL) return;
    if (event.isUiEvent) {
      if (event.type !== Blockly.Events.BLOCK_DRAG) return;
      if (event.isStart) {
        const block = blockIdOf(workspace.getBlockById(event.blockId)?.type);
        if (block) {
          hint = block;
          dragged = true;
        }
        return;
      }
      // The end of a drag: check the chains once the drop has settled.
    } else if (!dragged) {
      const type =
        event.json?.type ?? event.oldJson?.type ?? (event.blockId && workspace.getBlockById(event.blockId)?.type);
      const block = blockIdOf(type);
      if (block) hint = block;
    }
    if (!pending) {
      pending = true;
      setTimeout(settle, 0);
    }
  };
  workspace.addChangeListener(listener);

  const resize = new ResizeObserver(() => Blockly.svgResize(workspace));
  resize.observe(element);

  // Follow the page's theme: the settings set `data-theme` on <html>
  // (absent: follow the system), and the system setting can change too.
  const followTheme = () => {
    const theme = isDark() ? darkTheme() : Blockly.Themes.Classic;
    if (workspace.getTheme() !== theme) workspace.setTheme(theme);
  };
  const themeAttribute = new MutationObserver(followTheme);
  themeAttribute.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });
  const systemTheme = window.matchMedia('(prefers-color-scheme: dark)');
  systemTheme.addEventListener('change', followTheme);
  followTheme();

  // The robot. Every move glides one block from where it is (or from
  // the palette) to where it goes (or back to the palette), then snaps it
  // in. Nothing is reported as an edit: the core plays the move itself.
  let disposed = false;
  const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)');
  const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

  // The block at `index` in `zone`'s chain, or the entry point for -1.
  const blockAt = (zone, index) => {
    let block = entries.get(zone);
    for (let i = -1; i < index && block; i++) block = block.getNextBlock();
    return block;
  };

  // Where the palette shows block `id`, in workspace coordinates.
  const paletteSpot = (id) => {
    const flyout = workspace.getFlyout()?.getWorkspace();
    const shown = flyout?.getTopBlocks(false).find((block) => block.type === blockType(id));
    if (!shown) return null;
    const box = shown.getSvgRoot().getBoundingClientRect();
    return Blockly.utils.svgMath.screenToWsCoordinates(
      workspace,
      new Blockly.utils.Coordinate(box.left, box.top),
    );
  };

  // Where `block` sits once connected after `previous`.
  const spotAfter = (previous, block) => {
    Blockly.renderManagement.triggerQueuedRenders(workspace);
    const offset = block.previousConnection.getOffsetInBlock();
    return new Blockly.utils.Coordinate(
      previous.nextConnection.x - offset.x,
      previous.nextConnection.y - offset.y,
    );
  };

  const glide = (block, to, fade) =>
    new Promise((resolve) => {
      const from = block.getRelativeToSurfaceXY();
      const root = block.getSvgRoot();
      const duration = reducedMotion.matches ? 0 : GLIDE_MS;
      const start = performance.now();
      const frame = (now) => {
        if (disposed) return resolve();
        const t = duration === 0 ? 1 : Math.min(1, (now - start) / duration);
        // Ease in and out.
        const k = t < 0.5 ? 2 * t * t : 1 - (-2 * t + 2) ** 2 / 2;
        internally(() =>
          block.moveTo(new Blockly.utils.Coordinate(from.x + (to.x - from.x) * k, from.y + (to.y - from.y) * k)),
        );
        if (fade) root.style.opacity = String(1 - k * 0.8);
        if (t < 1) requestAnimationFrame(frame);
        else resolve();
      };
      requestAnimationFrame(frame);
    });

  // Takes `block` out of its chain, closing the gap behind it.
  const lift = (block) =>
    internally(() => {
      block.unplug(true);
      block.bringToFront();
    });

  const snap = (block, zone, index) =>
    internally(() => {
      blockAt(zone, index - 1).nextConnection.connect(block.previousConnection);
    });

  const showTarget = (zone, index) => {
    const near = blockAt(zone, index - 1);
    if (near) workspace.scrollBoundsIntoView(near.getBoundingRectangle(), 48);
  };

  const animateMove = async (move) => {
    if (move.type === 'remove') {
      const block = blockAt(move.from.zone, move.from.index);
      lift(block);
      layoutZones();
      const spot = paletteSpot(blockIdOf(block.type)) ?? new Blockly.utils.Coordinate(-200, 0);
      await glide(block, spot, true);
      internally(() => block.dispose(false));
      return;
    }
    let block;
    if (move.type === 'place') {
      block = internally(() => {
        const created = workspace.newBlock(blockType(move.block));
        created.initSvg();
        created.render();
        const spot = paletteSpot(move.block);
        if (spot) created.moveTo(spot);
        created.bringToFront();
        return created;
      });
    } else {
      block = blockAt(move.from.zone, move.from.index);
      lift(block);
    }
    layoutZones();
    showTarget(move.to.zone, move.to.index);
    await glide(block, spotAfter(blockAt(move.to.zone, move.to.index - 1), block), false);
    if (disposed) return;
    snap(block, move.to.zone, move.to.index);
  };

  return {
    /**
     * Plays the robot's `moves` (JSON array of core moves) one after the
     * other. After each one the editor shows the new chains and
     * `onStep(index)` lets the core play it; `onDone()` follows the last.
     * Stops quietly if the editor is disposed meanwhile.
     */
    async animate(moves, onStep, onDone) {
      moves = JSON.parse(moves);
      for (const [index, move] of moves.entries()) {
        // A pause between moves, so each one can be followed.
        if (index > 0) await wait(STEP_PAUSE_MS);
        if (disposed) return;
        await animateMove(move);
        if (disposed) return;
        layoutZones();
        shown = JSON.stringify(readChains());
        hint = null;
        dragged = false;
        onStep(index);
      }
      onDone();
    },
    /** Shows `chains` (JSON, zone id to block ids) without reporting an edit. */
    render(chains) {
      chains = JSON.parse(chains);
      internally(() => {
        for (const block of workspace.getTopBlocks(false)) {
          if (!block.type.startsWith(ENTRY_PREFIX)) block.dispose(false);
        }
        for (const [zone, entry] of entries) {
          entry.nextConnection.targetBlock()?.dispose(false);
          let previous = entry;
          for (const id of chains[zone] ?? []) {
            const block = workspace.newBlock(blockType(id));
            block.initSvg();
            previous.nextConnection.connect(block.previousConnection);
            previous = block;
          }
        }
        // Lay the chains out only once every block is connected.
        workspace.render();
      });
      layoutZones();
      shown = JSON.stringify(readChains());
      hint = null;
      dragged = false;
    },
    /** Removes the editor from the page. */
    dispose() {
      disposed = true;
      registerUndo(workspace, null);
      resize.disconnect();
      themeAttribute.disconnect();
      systemTheme.removeEventListener('change', followTheme);
      workspace.removeChangeListener(listener);
      workspace.dispose();
    },
    /** For tests and debugging. */
    workspace,
  };
}
