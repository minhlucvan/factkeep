import { chromium } from 'playwright-core';
import fs from 'node:fs';
const key = fs.readFileSync('/tmp/fk-mobile-lab/key.txt','utf8').match(/fk_[a-z0-9]+/)[0];
const browser = await chromium.launch({ executablePath: '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', headless: true });
const context = await browser.newContext({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true, colorScheme: 'light' });
const page = await context.newPage();
await page.goto('http://127.0.0.1:4610/sign-in');
await page.fill('#key', key);
await Promise.all([page.waitForLoadState('domcontentloaded'), page.locator('button').filter({ hasText: 'Sign in' }).click()]);
await page.waitForFunction(() => { const m = document.querySelector('#main'); return m && m.textContent && !m.textContent.includes('Opening'); });
await page.waitForTimeout(500);
const data = await page.evaluate(() => {
  const sels = ['#bar','#bar .ib','#scroll','#page','.pic','#title','.today > .soft','.week','.week button','.week button.now','.week button small','.week button b','.part','.part-head','.part-head h2','.part > .soft','.button.quiet','.quiet-link','.news'];
  const out = {};
  for (const sel of sels) {
    const el = document.querySelector(sel); if (!el) continue; const r = el.getBoundingClientRect(); const c = getComputedStyle(el);
    out[sel] = { rect: [r.x,r.y,r.width,r.height].map(v => Math.round(v*10)/10), color: c.color, bg: c.backgroundColor, font: c.font, fontWeight: c.fontWeight, fontSize: c.fontSize, lineHeight: c.lineHeight, letterSpacing: c.letterSpacing, padding: c.padding, margin: c.margin, borderRadius: c.borderRadius, gap: c.gap, display: c.display, alignItems: c.alignItems, justifyContent: c.justifyContent, border: c.border };
  }
  return out;
});
console.log(JSON.stringify(data, null, 2));
await browser.close();
