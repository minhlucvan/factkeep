#!/usr/bin/env node
// Capture a live Factkeep web screen as the reference for a mobile port.
// Usage: node capture-reference.mjs --url http://127.0.0.1:4610 --key fk_... --out ../reference/today
import { chromium } from 'playwright-core';
import fs from 'node:fs';
import path from 'node:path';

const args = Object.fromEntries(
  process.argv.slice(2).reduce((pairs, value, index, all) => {
    if (value.startsWith('--')) pairs.push([value.slice(2), all[index + 1]]);
    return pairs;
  }, []),
);
const url = args.url ?? process.env.FACTKEEP_URL ?? 'http://127.0.0.1:4610';
const key = args.key ?? process.env.FACTKEEP_KEY;
const out = path.resolve(args.out ?? '../reference/today');
const width = Number(args.width ?? 390);
const height = Number(args.height ?? 844);
if (!key) {
  console.error('Pass --key or set FACTKEEP_KEY.');
  process.exit(2);
}
fs.mkdirSync(out, { recursive: true });

const executablePath = process.env.CHROME_PATH ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
const browser = await chromium.launch({ executablePath, headless: true });
const context = await browser.newContext({
  viewport: { width, height },
  deviceScaleFactor: 2,
  isMobile: true,
  hasTouch: true,
  colorScheme: 'light',
  locale: 'en-US',
});
const page = await context.newPage();
const started = Date.now();
await page.goto(`${url}/sign-in`, { waitUntil: 'domcontentloaded' });
await page.fill('#key', key);
await Promise.all([
  page.waitForLoadState('domcontentloaded'),
  page.locator('button').filter({ hasText: 'Sign in' }).click(),
]);
// The app paints after its script and first data request. Wait for the main region to leave its empty state.
await page.waitForFunction(() => {
  const main = document.querySelector('#main');
  return main && main.textContent && !main.textContent.includes('Opening');
}, null, { timeout: 30000 });
await page.waitForTimeout(800);
const readyMs = Date.now() - started;
const title = await page.title();
const finalUrl = page.url();
const bodyText = await page.locator('body').innerText();
const html = await page.content();
await page.screenshot({ path: path.join(out, 'web.png') });
let aria = '';
try { aria = await page.locator('body').ariaSnapshot(); } catch (error) { aria = `ariaSnapshot unavailable: ${error}`; }
fs.writeFileSync(path.join(out, 'web.html'), html);
fs.writeFileSync(path.join(out, 'web.aria.txt'), aria);
fs.writeFileSync(path.join(out, 'web.txt'), bodyText);
fs.writeFileSync(path.join(out, 'web.meta.json'), JSON.stringify({ url: finalUrl, title, width, height, deviceScaleFactor: 2, readyMs, capturedAt: new Date().toISOString() }, null, 2));
console.log(JSON.stringify({ out, title, finalUrl, readyMs, bytes: fs.statSync(path.join(out, 'web.png')).size }, null, 2));
await browser.close();
