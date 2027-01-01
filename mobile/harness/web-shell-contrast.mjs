#!/usr/bin/env node
// Computes WCAG 2.x contrast for the text/background colour pairs the web app's own CSS uses.
// Round 31: fills the 'rendered web-content contrast not measured' gap for the web shell as a
// computed-from-tokens audit (the native design system has its own token audit in PERF-A11Y.md).
// Round 32 (after the independent audit): models same-rule opacity, so C-2 — the Tiptap empty-editor
// placeholder `--soft` at `opacity:.75` (3.18:1 light / 4.05:1 dark) — is measured; opacity states set
// by a parent/group selector or a separate hover rule are listed as not assessed.
//
// Usage: node mobile/harness/web-shell-contrast.mjs           (audit report: table + summary; exit 0 — findings are recorded)
//        node mobile/harness/web-shell-contrast.mjs --check   (gate: exit 1 if any text pair is below its bar)
//        node mobile/harness/web-shell-contrast.mjs --json    (machine-readable)
//
// It reads every CSS rule under web/design, web/app and web/client that sets `color` (243 rules at R31),
// resolves the `light-dark(...)` colour tokens from web/design/app.css, and checks each distinct
// text-on-background pair in both themes. Rules whose colour is inherited are treated as `--ink`
// (the body colour); `color-mix(...)` and dynamic tokens (`--dot`, undefined `--bad`) are reported
// as skipped; a rule with `color` and no `background` is assumed to sit on `--bg` unless its colour
// is `--on` or `--bg` (those only make sense on a coloured surface set by another rule).
// A rule that sets both `color` and `opacity` (<1) is measured at the effective blended colour.
// Thresholds: WCAG 2.2 AA normal text 4.5:1; non-text boundaries (`--line` used as a colour) 3:1.
// NOT measured: anti-aliased rendered pixels (a Pillow spot check on the R25 screenshots is in the
// R31 evidence notes); disabled states (WCAG-exempt); focus rings; large-text 3:1 exceptions;
// opacity applied by a parent/group selector or a separate hover rule (listed as opacity states).
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const read = (p) => fs.readFileSync(path.join(root, p), 'utf8');
const cssFiles = [];
function walk(dir) {
  for (const e of fs.readdirSync(path.join(root, dir), { withFileTypes: true })) {
    const rel = dir + '/' + e.name;
    if (e.isDirectory()) { if (e.name !== 'node_modules') walk(rel); } else if (e.name.endsWith('.css')) cssFiles.push(rel);
  }
}
for (const d of ['web/design', 'web/app', 'web/client']) if (fs.existsSync(path.join(root, d))) walk(d);

// Colour tokens: `--name: light-dark(light, dark)` anywhere in the stylesheets (:root in app.css; --bad in
// shared.css; the drawing dots are per-class and are skipped as dynamic).
const tokens = {};
for (const f of cssFiles) {
  const text = read(f);
  for (const m of text.matchAll(/--([a-z0-9-]+):\s*light-dark\(([^,]+),([^)]+)\)/g)) tokens[m[1]] = [m[2].trim(), m[3].trim()];
}


const hex = (v) => {
  const m = /^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/.exec(v);
  if (!m) return null;
  const h = m[1].length === 3 ? m[1].split('').map((c) => c + c).join('') : m[1];
  return [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16));
};
function single(expr, mode) {
  let e = expr.trim();
  if (e === 'inherit') return tokens.ink ? tokens.ink[mode] : null;
  const v = /^var\(--([a-z0-9-]+)(?:,\s*([^)]+))?\)$/.exec(e);
  if (v) {
    if (tokens[v[1]]) return tokens[v[1]][mode];
    if (v[2] && hex(v[2].trim())) return v[2].trim();
    return null;
  }
  return hex(e) ? e : null;
}
function resolve(expr) {
  const e = expr.trim();
  // `inherit` takes the body colour (--ink) — the web app's text colour unless a rule sets one.
  if (e === 'inherit') return { light: tokens.ink[0], dark: tokens.ink[1], token: 'ink', inherited: true };
  if (e === 'none' || e === 'transparent') return { skip: 'background ' + e };
  if (e.startsWith('color-mix(')) return { skip: 'color-mix()' };
  const ld = /^light-dark\((.+),\s*([^,]+)\)$/.exec(e);
  if (ld) {
    const l = single(ld[1], 0), d = single(ld[2], 1);
    if (!l || !d) return { skip: 'unresolved light-dark' };
    return { light: l, dark: d };
  }
  const v = /^var\(--([a-z0-9-]+)(?:,\s*([^)]+))?\)$/.exec(e);
  if (v) {
    if (tokens[v[1]]) return { light: tokens[v[1]][0], dark: tokens[v[1]][1], token: v[1] };
    if (v[2] && hex(v[2].trim())) return { light: v[2].trim(), dark: v[2].trim(), fallback: true };
    return { skip: 'unknown token --' + v[1] };
  }
  if (hex(e)) return { light: e, dark: e };
  return { skip: 'unparsed colour' };
}

const lin = (c) => { c /= 255; return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4); };
const lum = (rgb) => 0.2126 * lin(rgb[0]) + 0.7152 * lin(rgb[1]) + 0.0722 * lin(rgb[2]);
const ratio = (a, b) => { const x = lum(a), y = lum(b); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };
// a foreground at opacity a over an opaque background
const blend = (rgb, bg, a) => rgb.map((c, i) => Math.round(a * c + (1 - a) * bg[i]));

const pairs = new Map(); // key -> { fg, bg, token, selectors:Set, files:Set, bars:Set }
let ruleCount = 0, colourRules = 0;
const skips = new Map(); // reason -> count
const opacityStates = []; // opacity < 1 rules without their own colour: parent/group/hover/state opacity (not assessed)
let opacityDisabled = 0; // disabled selectors (WCAG-exempt)
const hexOf = (rgb) => '#' + rgb.map((c) => c.toString(16).padStart(2, '0')).join('');
for (const file of cssFiles) {
  const text = read(file);
  for (const m of text.matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
    ruleCount++;
    const sel = m[1].trim().replace(/\s+/g, ' ').slice(0, 80);
    const body = m[2];
    const cm = /(?:^|;)\s*color:\s*([^;]+)/.exec(body);
    const om = /(?:^|;)\s*opacity:\s*([0-9.]+)/.exec(body);
    const op = om ? parseFloat(om[1]) : 1;
    if (!cm) {
      // opacity set by a selector that has no colour of its own: a parent/group dim, a hover rule, a state.
      if (op < 1 && op > 0 && !/^(from|to|\d+%)$/.test(sel)) {
        if (/:disabled|\[data-disabled\]/.test(sel)) opacityDisabled++;
        else opacityStates.push({ selector: sel, opacity: op, file });
      }
      continue;
    }
    if (op === 0) { skips.set('fg: opacity 0 (hidden by default)', (skips.get('fg: opacity 0 (hidden by default)') || 0) + 1); continue; }
    colourRules++;
    const bm = /(?:^|;)\s*background(?:-color)?:\s*([^;]+)/.exec(body);
    const fg = resolve(cm[1]);
    if (fg.skip) { skips.set('fg: ' + fg.skip, (skips.get('fg: ' + fg.skip) || 0) + 1); continue; }
    let bgExpr = bm ? bm[1].trim() : 'var(--bg)';
    // A colour-only rule on a coloured surface: `--on` and `--bg` only make sense on a coloured background set elsewhere.
    if (!bm && fg.token && (fg.token === 'on' || fg.token === 'bg')) { skips.set('assumed-bg skipped for --' + fg.token + ' (surface set by another rule)', 1 + (skips.get('assumed-bg skipped for --' + fg.token + ' (surface set by another rule)') || 0)); continue; }
    const bg = resolve(bgExpr);
    if (bg.skip) { skips.set('bg: ' + bg.skip, (skips.get('bg: ' + bg.skip) || 0) + 1); continue; }
    // Same-rule opacity: the whole element (and its text) blends over the assumed background.
    let fgLight = fg.light, fgDark = fg.dark;
    if (op < 1) {
      fgLight = hexOf(blend(hex(fg.light), hex(bg.light), op));
      fgDark = hexOf(blend(hex(fg.dark), hex(bg.dark), op));
    }
    const key = [fg.light, fg.dark, '|', bg.light, bg.dark, '|', op].join(' ');
    if (!pairs.has(key)) {
      const fgName = (fg.token ? '--' + fg.token : cm[1].trim()) + (op < 1 ? ' @ opacity ' + op : '');
      const bgName = bg.token ? '--' + bg.token : bgExpr.trim();
      pairs.set(key, { fg, bg, fgLight, fgDark, fgName, bgName, opacity: op, selectors: new Set(), files: new Set(), bars: new Set() });
    }
    const p = pairs.get(key);
    if (p.selectors.size < 3) p.selectors.add(sel);
    p.files.add(file);
    const bar = (fg.token === 'line' || (fg.light === bg.light && fg.dark === bg.dark)) ? 3 : 4.5;
    p.bars.add(bar);
  }
}

const rows = [];
for (const p of pairs.values()) {
  const l = ratio(hex(p.fgLight), hex(p.bg.light));
  const d = ratio(hex(p.fgDark), hex(p.bg.dark));
  const bar = Math.max(...p.bars);
  rows.push({ pair: p.fgName + ' on ' + p.bgName, fg: p.fg.light + ' / ' + p.fg.dark, effectiveFg: p.fgLight + ' / ' + p.fgDark, bg: p.bg.light + ' / ' + p.bg.dark, opacity: p.opacity, light: l, dark: d, bar, ok: l >= bar && d >= bar, selectors: [...p.selectors], files: [...p.files] });
}
rows.sort((a, b) => Math.min(a.light, a.dark) - Math.min(b.light, b.dark));
const pass = rows.filter((r) => r.ok).length, fail = rows.length - pass;
const minL = Math.min(...rows.map((r) => r.light)), minD = Math.min(...rows.map((r) => r.dark)), minBoth = Math.min(minL, minD);

if (process.argv.includes('--json')) {
  console.log(JSON.stringify({ tokens: Object.keys(tokens).length, cssFiles: cssFiles.length, rules: ruleCount, colourRules, pairs: rows.length, pass, fail, minLight: +minL.toFixed(2), minDark: +minD.toFixed(2), skips: Object.fromEntries(skips), opacityStates, opacityDisabled, rows }, null, 2));
} else {
  console.log('web-shell contrast (computed from the app CSS; WCAG 2.2 AA normal text 4.5:1, non-text 3:1)');
  console.log('tokens ' + Object.keys(tokens).length + ' · CSS files ' + cssFiles.length + ' · rules ' + ruleCount + ' · rules with color ' + colourRules + ' · distinct text/bg pairs ' + rows.length);
  console.log('');
  console.log('pair'.padEnd(46) + 'light'.padStart(7) + 'dark'.padStart(7) + 'bar'.padStart(6) + '  result');
  for (const r of rows) console.log(r.pair.slice(0, 45).padEnd(46) + r.light.toFixed(2).padStart(7) + r.dark.toFixed(2).padStart(7) + String(r.bar).padStart(6) + '  ' + (r.ok ? 'PASS' : 'FAIL'));
  console.log('');
  console.log('PASS ' + pass + ' / ' + rows.length + ' pairs; lowest light ' + minL.toFixed(2) + ':1, lowest dark ' + minD.toFixed(2) + ':1');
  if (skips.size) console.log('skipped (not assessed): ' + [...skips.entries()].map(([k, v]) => k + ' ×' + v).join('; '));
  if (opacityStates.length) console.log('opacity states not assessed (set by a selector/parent without its own colour; not in the pass/fail counts): ' + opacityStates.map((o) => o.selector + ' opacity ' + o.opacity).join('; '));
  if (opacityDisabled) console.log('disabled opacity states (WCAG-exempt, not assessed): ' + opacityDisabled + ' rule(s)');
  console.log(fail === 0 ? 'WEB-SHELL CONTRAST: PASS' : 'WEB-SHELL CONTRAST: ' + fail + ' pair(s) below AA — web-app findings, recorded in the R31/R32 audit (not fixed here)');
}
// Report mode exits 0 so the audit can record product findings; --check is the gate.
process.exit(process.argv.includes('--check') && fail > 0 ? 1 : 0);
