#!/usr/bin/env node
// Design-system gate: tokens are the single source (generated sync + contrast), shells consume the
// generated tables and use no raw colours outside the theme, every documented building block exists
// in BOTH shells, the handbook exists, and the component gallery evidence is present and non-blank.
// Usage: node mobile/harness/design-system-gate.mjs   (exit 0 = PASS)
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const at = (rel) => path.join(root, rel);
const read = (rel) => fs.readFileSync(at(rel), 'utf8');
const exists = (rel) => fs.existsSync(at(rel));
const checks = [];
function check(name, problems, detail) { checks.push({ name, ok: problems.length === 0, problems, detail }); }

// ---- 1. tokens.json -------------------------------------------------------
const tokens = JSON.parse(read('mobile/design/tokens.json'));
const tokProblems = [];
const isHex = (s) => typeof s === 'string' && s.length === 7 && s[0] === '#' && [...s.slice(1)].every((c) => '0123456789abcdefABCDEF'.includes(c));
if (tokens.name !== 'factkeep-mobile') tokProblems.push('name must be factkeep-mobile');
if (tokens.version !== 1) tokProblems.push('version must be 1');
const themes = ['light', 'dark'];
for (const t of themes) {
  const p = tokens.color?.[t] ?? {};
  for (const k of Object.keys(p)) if (!isHex(p[k])) tokProblems.push('colour ' + t + '.' + k + ' is not #RRGGBB');
}
const lk = Object.keys(tokens.color?.light ?? {}).sort().join(',');
const dk = Object.keys(tokens.color?.dark ?? {}).sort().join(',');
if (lk !== dk) tokProblems.push('light/dark palette keys differ');
for (const [group, keys] of [['spacing', ['xxs','xs','sm','md','screen','lg','section','card','header','xl']], ['radius', ['card','input','button','tile','pill','chip','hero','deviceTile','keyPill','smallButton','sheet']], ['size', ['iconTile','iconTileSmall','iconTileIcon','heroTile','heroIcon','dayCellWidth','dayCellHeight','primaryButton','secondaryButton','quietButton','smallDanger','deviceTile','deviceTileIcon','toolPill']]]) {
  for (const k of keys) if (typeof tokens[group]?.[k] !== 'number') tokProblems.push('missing numeric ' + group + '.' + k);
}
for (const k of ['sidePadding','cardPadding','rowInset','screenStart','topBarHeight','tabBarHeight','minTarget','screenWidth','screenHeight']) if (typeof tokens.platform?.swift?.[k] !== 'number') tokProblems.push('missing platform.swift.' + k);
for (const k of ['sidePadding','cardInset','rowInset','topBarHeight','tabBarHeight','target']) if (typeof tokens.platform?.android?.[k] !== 'number') tokProblems.push('missing platform.android.' + k);
const typeNames = (tokens.type ?? []).map((r) => r.name);
if (new Set(typeNames).size !== typeNames.length) tokProblems.push('duplicate type role names');
for (const r of tokens.type ?? []) {
  if (typeof r.size !== 'number' || typeof r.lineHeight !== 'number') tokProblems.push('type ' + r.name + ': size/lineHeight');
  if (![400, 500, 600, 700].includes(r.weight)) tokProblems.push('type ' + r.name + ': weight must be 400/500/600/700');
  if (!['system', 'mono'].includes(r.family)) tokProblems.push('type ' + r.name + ': family system|mono');
}
check('tokens-schema', tokProblems, (tokens.type ?? []).length + ' type roles, ' + Object.keys(tokens.color?.light ?? {}).length + ' colours x 2 themes, ' + Object.keys(tokens.spacing ?? {}).length + ' spacing, ' + Object.keys(tokens.radius ?? {}).length + ' radii, ' + Object.keys(tokens.size ?? {}).length + ' sizes');

// ---- 2. contrast from the tokens ------------------------------------------
function lum(hex) {
  const c = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((v) => (v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4)));
  return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
}
function contrast(a, b) { const la = lum(a), lb = lum(b); const hi = Math.max(la, lb), lo = Math.min(la, lb); return (hi + 0.05) / (lo + 0.05); }
const conProblems = [];
let conMin = 99;
for (const t of themes) for (const pair of tokens.contrast ?? []) {
  const p = tokens.color[t];
  if (!p[pair.fg] || !p[pair.bg]) { conProblems.push('contrast pair ' + pair.fg + '/' + pair.bg + ' missing in ' + t); continue; }
  const v = contrast(p[pair.fg], p[pair.bg]); conMin = Math.min(conMin, v);
  if (v < pair.min) conProblems.push(t + ' ' + pair.fg + ' on ' + pair.bg + ' = ' + v.toFixed(2) + ' < ' + pair.min);
}
check('contrast', conProblems, (tokens.contrast ?? []).length + ' pairs x 2 themes; min ' + conMin.toFixed(2) + ':1 (min required ' + Math.min(...(tokens.contrast ?? []).map((p) => p.min)) + ':1)');

// ---- 3. generated sync ----------------------------------------------------
const syncProblems = [];
try { execFileSync(process.execPath, [at('mobile/harness/design-tokens.mjs'), '--check'], { cwd: root, stdio: 'pipe' }); } catch (e) { syncProblems.push('generated token files are stale or missing — run node mobile/harness/design-tokens.mjs'); }
for (const rel of [tokens.generated?.swift, tokens.generated?.kotlin]) { if (!rel || !exists(rel)) syncProblems.push('generated file missing: ' + rel); }
check('generated-sync', syncProblems, 'mobile/harness/design-tokens.mjs --check: GeneratedTokens.swift + GeneratedTokens.kt in sync with tokens.json');

// ---- 4. shells consume the generated tables, no raw colours outside theme --
const wiringProblems = [];
const swiftTheme = read('mobile/swift/Mvp/Theme.swift');
if (!swiftTheme.includes('FKGenerated.')) wiringProblems.push('Swift Theme.swift does not read FKGenerated');
const kotlinTokens = read(tokens.generated.kotlin.replace('GeneratedTokens.kt', 'FactkeepTokens.kt'));
if (!kotlinTokens.includes('FkGenerated.')) wiringProblems.push('Kotlin FactkeepTokens.kt does not read FkGenerated');
const swiftDir = at('mobile/swift/Mvp');
for (const f of fs.readdirSync(swiftDir).filter((n) => n.endsWith('.swift'))) {
  if (f === 'GeneratedTokens.swift' || f === 'Theme.swift') continue;
  const t = read('mobile/swift/Mvp/' + f);
  if (t.includes('Color(hex:') || t.includes('Color(red:') || t.includes('#colorLiteral')) wiringProblems.push('raw colour in ' + f + ' (use FKP tokens)');
}
const kotlinThemeDir = at('mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/theme');
const kotlinUiDir = at('mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui');
function walkKt(dir, out = []) { for (const e of fs.readdirSync(dir, { withFileTypes: true })) { const p = path.join(dir, e.name); if (e.isDirectory()) walkKt(p, out); else if (e.name.endsWith('.kt')) out.push(p); } return out; }
for (const abs of walkKt(kotlinUiDir)) {
  if (path.dirname(abs) === kotlinThemeDir) continue;
  const t = fs.readFileSync(abs, 'utf8');
  if (t.includes('Color(0x')) wiringProblems.push('raw colour in ' + path.relative(root, abs) + ' (use FkTheme.colors)');
}
check('theme-wiring', wiringProblems, 'both shells derive their theme from the generated tokens; no raw colours outside Theme.swift / GeneratedTokens.swift / ui/theme');

// ---- 5. building-block inventory in both shells ---------------------------
const inv = JSON.parse(read('mobile/design/components.json'));
const invProblems = [];
let anchors = 0;
const ids = new Set();
for (const c of inv.components ?? []) {
  if (ids.has(c.id)) invProblems.push('duplicate component id ' + c.id); ids.add(c.id);
  for (const [shell, list] of [['swift', c.swift], ['android', c.android]]) {
    if (!Array.isArray(list) || list.length === 0) { invProblems.push(c.id + ': no ' + shell + ' anchor'); continue; }
    for (const [file, match] of list) {
      anchors += 1;
      if (!exists(file)) invProblems.push(c.id + ': missing file ' + file);
      else if (!read(file).includes(match)) invProblems.push(c.id + ': ' + shell + ' anchor not found in ' + file + ' — ' + match);
    }
  }
}
check('component-inventory', invProblems, (inv.components ?? []).length + ' building blocks x 2 shells (' + anchors + ' source anchors); all present in Swift and Compose');

// ---- 6. gallery evidence --------------------------------------------------
const galProblems = [];
let galFiles = 0;
function pngInfo(abs) {
  const b = fs.readFileSync(abs);
  const sig = [137, 80, 78, 71, 13, 10, 26, 10];
  if (b.length < 24 || sig.some((v, i) => b[i] !== v)) return null;
  return { bytes: b.length, w: b.readUInt32BE(16), h: b.readUInt32BE(20) };
}
for (const shell of ['swift', 'android']) {
  const g = inv.gallery?.[shell];
  if (!g || !exists(g.dir)) { galProblems.push(shell + ': gallery dir missing (' + (g?.dir ?? 'unset') + ')'); continue; }
  const files = fs.readdirSync(at(g.dir)).filter((n) => n.startsWith('gallery-') && n.endsWith('.png'));
  galFiles += files.length;
  for (const page of g.pages ?? []) for (const theme of g.themes ?? []) {
    const hit = files.find((n) => n.includes('-' + page + '-') && n.includes('-' + theme));
    if (!hit) { galProblems.push(shell + ': no gallery PNG for page ' + page + ' / ' + theme); continue; }
    const info = pngInfo(path.join(at(g.dir), hit));
    if (!info) galProblems.push(shell + ': ' + hit + ' is not a readable PNG');
    else if (info.w < 300 || info.h < 400) galProblems.push(shell + ': ' + hit + ' too small (' + info.w + 'x' + info.h + ')');
    else if (info.bytes < 12000) galProblems.push(shell + ': ' + hit + ' suspiciously small (' + info.bytes + ' bytes — blank?)');
  }
  if (g.require200) {
    const hit = files.find((n) => n.includes('200'));
    if (!hit) galProblems.push(shell + ': no 200% font gallery PNG (name it gallery-<page>-font200-<theme>.png)');
  }
}
check('gallery-evidence', galProblems, galFiles + ' gallery PNGs (light + dark pages, non-blank); Android includes 200% text evidence');

// ---- 7. handbook + pointer -------------------------------------------------
const docProblems = [];
if (!exists('mobile/design/system.md')) docProblems.push('mobile/design/system.md missing');
else {
  const t = read('mobile/design/system.md');
  if (t.length < 4000) docProblems.push('system.md too short (' + t.length + ' chars)');
  if (!t.includes('tokens.json')) docProblems.push('system.md does not reference tokens.json');
  if (!t.includes('Building blocks') && !t.includes('building blocks')) docProblems.push('system.md has no building-blocks section');
  if (!t.includes('Definition of done') && !t.includes('definition of done')) docProblems.push('system.md has no definition-of-done section');
}
if (!read('mobile/design/mvp.md').includes('system.md')) docProblems.push('mobile/design/mvp.md does not point to system.md');
check('handbook', docProblems, 'mobile/design/system.md exists and covers theme/building blocks/definition of done; mvp.md points to it');

// ---- report ---------------------------------------------------------------
let pass = 0;
for (const c of checks) {
  console.log((c.ok ? 'PASS    ' : 'FAIL    ') + c.name.padEnd(22) + (c.detail ?? ''));
  if (!c.ok) for (const p of c.problems.slice(0, 12)) console.log('          - ' + p);
  if (c.ok) pass += 1;
}
const bad = checks.filter((c) => !c.ok);
console.log('design-system: ' + (bad.length === 0 ? 'PASS' : 'FAIL') + ' (' + pass + '/' + checks.length + ' checks; ' + (inv.components ?? []).length + ' building blocks; ' + galFiles + ' gallery PNGs; ' + (tokens.type ?? []).length + ' type roles)');
process.exit(bad.length === 0 ? 0 : 1);