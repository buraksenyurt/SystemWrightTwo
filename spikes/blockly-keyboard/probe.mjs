// Step 1: list the keyboard shortcuts Blockly 13 registers, so the probe
// presses the real bindings instead of guessed ones.
import { chromium } from 'playwright';
import { pathToFileURL } from 'node:url';
import { resolve } from 'node:path';

const browser = await chromium.launch();
const page = await browser.newPage();
page.on('pageerror', (error) => console.error('page error:', error.message));
await page.goto(pathToFileURL(resolve('index.html')).href);
await page.waitForFunction(() => window.workspace);

const shortcuts = await page.evaluate(() => {
  const registry = Blockly.ShortcutRegistry.registry;
  return Object.keys(registry.getRegistry()).sort().map((name) => [
    name,
    registry.getKeyCodesByShortcutName(name),
  ]);
});
for (const [name, codes] of shortcuts) console.log(name.padEnd(28), codes.join(' | '));
console.log('keyboard nav active:', await page.evaluate(() => Blockly.keyboardNavigationController.getIsActive()));
await browser.close();
