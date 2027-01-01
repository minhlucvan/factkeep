#!/usr/bin/env node
// CANDIDATE reference-side contract gate for the Today slice (drop-in replacement
// for mobile/harness/check-reference.mjs; not wired into run-gates.mjs unless the
// lead adopts it). It validates the captured reference package and the Today DOM
// contract; it never reads native code or generated Swift/Kotlin.
//
// Usage:
//   node mobile/harness/check-reference.candidate.mjs
//   node mobile/harness/check-reference.candidate.mjs --dir mobile/reference/today \
//        --json-out mobile/reference/today/reference-check.json
//
// Exit codes: 0 all checks pass; 1 one or more gaps; 2 usage error.
// The full JSON report is printed to stdout; --json-out also writes it to a file.
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import crypto from 'node:crypto';
import { fileURLToPath } from 'node:url';

const TOOL = 'check-reference.mjs';
const VERSION = '1.0.0-candidate';
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');

const DAYS = [
  { label: 'Wednesday 30 December', short: 'Wed', number: '30', pressed: false },
  { label: 'Thursday 31 December', short: 'Thu', number: '31', pressed: true },
  { label: 'Friday 1 January', short: 'Fri', number: '1', pressed: false },
  { label: 'Saturday 2 January', short: 'Sat', number: '2', pressed: false },
  { label: 'Sunday 3 January', short: 'Sun', number: '3', pressed: false },
  { label: 'Monday 4 January', short: 'Mon', number: '4', pressed: false },
  { label: 'Tuesday 5 January', short: 'Tue', number: '5', pressed: false },
  { label: 'Wednesday 6 January', short: 'Wed', number: '6', pressed: false },
];
const SECTION_TITLES = ['Nothing waits for you', 'Your day', 'Went without you'];
const TOPBAR_LABELS = ['Show or hide the list of pages', 'Back', 'Forward'];
const REQUIRED_FILES = ['web.png', 'web.html', 'web.aria.txt', 'web.txt', 'web.meta.json'];
const OPTIONAL_STYLES = 'web.styles.json';
const STYLE_SELECTORS = [
  '#bar', '#bar .ib', '#scroll', '#page', '.pic', '#title', '.today > .soft', '.week',
  '.week button', '.week button.now', '.week button small', '.week button b', '.part',
  '.part-head', '.part-head h2', '.part > .soft', '.button.quiet', '.quiet-link', '.news',
];
const VISIBLE_TEXT = [
  'Today', 'Good morning, Me', 'Thursday 31 December', 'Nothing waits for you',
  'Your agents ask when they need you.', 'Your day', 'New task',
  'Nothing planned for this week.', 'Went without you', 'Everything', 'Nothing new.',
];

function usage() {
  console.log([
    'Check the captured Today reference package against the Today contract.',
    '',
    'Options:',
    '  --dir <path>            reference package directory (default mobile/reference/today)',
    '  --spec <path>           screen spec to cross-check (default mobile/spec/today.json)',
    '  --no-spec               skip the spec cross-check',
    '  --json-out <path>       also write the JSON report to this file',
    '  --allow-missing-styles  do not fail when web.styles.json is absent',
    '  --width/--height/--scale  expected CSS viewport and device scale (default 390/844/2)',
    '  --help                  this text',
  ].join('\n'));
}
function die(message) {
  console.error(`check-reference: ${message}`);
  process.exit(2);
}

function parseArgs(argv) {
  const args = {
    dir: 'mobile/reference/today',
    spec: 'mobile/spec/today.json',
    jsonOut: null,
    requireStyles: true,
    width: 390,
    height: 844,
    scale: 2,
  };
  const tokens = [];
  for (const arg of argv) {
    if (arg.startsWith('--') && arg.includes('=')) {
      const index = arg.indexOf('=');
      tokens.push(arg.slice(0, index), arg.slice(index + 1));
    } else {
      tokens.push(arg);
    }
  }
  for (let i = 0; i < tokens.length; i += 1) {
    const arg = tokens[i];
    const value = () => {
      if (i + 1 >= tokens.length) die(`${arg} needs a value`);
      i += 1;
      return tokens[i];
    };
    if (arg === '--dir') args.dir = value();
    else if (arg === '--spec') args.spec = value();
    else if (arg === '--json-out') args.jsonOut = value();
    else if (arg === '--width') args.width = Number(value());
    else if (arg === '--height') args.height = Number(value());
    else if (arg === '--scale') args.scale = Number(value());
    else if (arg === '--allow-missing-styles') args.requireStyles = false;
    else if (arg === '--no-spec') args.spec = null;
    else if (arg === '--help' || arg === '-h') { usage(); process.exit(0); }
    else die(`unknown argument: ${arg}`);
  }
  for (const key of ['width', 'height', 'scale']) {
    if (!Number.isFinite(args[key]) || args[key] <= 0) die(`--${key} must be a positive number`);
  }
  return args;
}

const args = parseArgs(process.argv.slice(2));
const dir = path.isAbsolute(args.dir) ? args.dir : path.join(root, args.dir);
const specPath = args.spec ? (path.isAbsolute(args.spec) ? args.spec : path.join(root, args.spec)) : null;
const display = (target) => {
  const rel = path.relative(root, target);
  return rel && !rel.startsWith('..') && !path.isAbsolute(rel) ? rel : target;
};

const checks = [];
let failed = 0;
function check(id, group, ok, detail) {
  const entry = { id, group, ok: Boolean(ok), detail };
  checks.push(entry);
  if (!entry.ok) failed += 1;
  return entry.ok;
}
function readText(file) {
  try {
    const value = fs.readFileSync(file, 'utf8');
    return value.length ? value : null;
  } catch {
    return null;
  }
}
function readJson(file) {
  const text = readText(file);
  if (text === null) return { ok: false, error: 'missing or empty' };
  try {
    return { ok: true, value: JSON.parse(text) };
  } catch (error) {
    return { ok: false, error: `invalid JSON: ${error.message}` };
  }
}
const escapeRegex = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

// --------------------------------------------------------------------------- #
// Package
// --------------------------------------------------------------------------- #
let dirExists = false;
try { dirExists = fs.statSync(dir).isDirectory(); } catch { dirExists = false; }
check('package.dir', 'package', dirExists, dirExists ? `reference package: ${display(dir)}` : `reference directory not found: ${display(dir)}`);

const fileInfo = {};
for (const name of [...REQUIRED_FILES, OPTIONAL_STYLES]) {
  try {
    const buffer = fs.readFileSync(path.join(dir, name));
    fileInfo[name] = { bytes: buffer.length, sha256: crypto.createHash('sha256').update(buffer).digest('hex') };
  } catch {
    fileInfo[name] = { bytes: null, sha256: null };
  }
}
const missingRequired = REQUIRED_FILES.filter((name) => fileInfo[name].bytes === null || fileInfo[name].bytes === 0);
const stylesPresent = fileInfo[OPTIONAL_STYLES].bytes !== null && fileInfo[OPTIONAL_STYLES].bytes > 0;
const stylesRequired = args.requireStyles;
check('package.files', 'package', missingRequired.length === 0, missingRequired.length === 0 ? `${REQUIRED_FILES.length} required files present and non-empty` : `missing or empty: ${missingRequired.join(', ')}`);
if (stylesRequired) {
  check('package.styles', 'package', stylesPresent, stylesPresent ? `${OPTIONAL_STYLES} present (${fileInfo[OPTIONAL_STYLES].bytes} bytes)` : `${OPTIONAL_STYLES} missing or empty`);
} else {
  check('package.styles', 'package', true, stylesPresent ? `${OPTIONAL_STYLES} present` : `${OPTIONAL_STYLES} missing (allowed by --allow-missing-styles)`);
}

const pngBuffer = (() => { try { return fs.readFileSync(path.join(dir, 'web.png')); } catch { return null; } })();
function inspectPng(buffer) {
  if (!buffer || buffer.length < 33) return { ok: false, error: 'web.png missing or too short' };
  const signature = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
  if (!buffer.subarray(0, 8).equals(signature)) return { ok: false, error: 'bad PNG signature' };
  let offset = 8;
  let width = null;
  let height = null;
  let sawIhdr = false;
  let sawIend = false;
  const idat = [];
  while (offset + 8 <= buffer.length) {
    const length = buffer.readUInt32BE(offset);
    const type = buffer.toString('ascii', offset + 4, offset + 8);
    const start = offset + 8;
    const end = start + length;
    if (end + 4 > buffer.length) return { ok: false, error: `truncated ${type} chunk` };
    if (type === 'IHDR') {
      sawIhdr = true;
      width = buffer.readUInt32BE(start);
      height = buffer.readUInt32BE(start + 4);
    }
    if (type === 'IDAT') idat.push(buffer.subarray(start, end));
    offset = end + 4;
    if (type === 'IEND') { sawIend = true; break; }
  }
  let idatInflates = false;
  let inflateError = null;
  try { zlib.inflateSync(Buffer.concat(idat)); idatInflates = idat.length > 0; } catch (error) { inflateError = String(error.message); }
  return {
    ok: sawIhdr && sawIend && idatInflates,
    width,
    height,
    sawIhdr,
    sawIend,
    idatInflates,
    inflateError,
    error: !sawIhdr ? 'missing IHDR' : !sawIend ? 'missing IEND' : !idatInflates ? `IDAT does not inflate: ${inflateError}` : null,
  };
}
const png = inspectPng(pngBuffer);
check('package.png', 'package', png.ok, png.ok ? `PNG integrity ok (IHDR, IDAT inflates, IEND): ${png.width}x${png.height}` : `PNG invalid: ${png.error}`);

// --------------------------------------------------------------------------- #
// Meta and dimensions
// --------------------------------------------------------------------------- #
const metaRead = readJson(path.join(dir, 'web.meta.json'));
const metaOk = check('meta.parse', 'meta', metaRead.ok, metaRead.ok ? 'web.meta.json parses' : `web.meta.json: ${metaRead.error}`);
const meta = metaRead.ok ? metaRead.value : {};
const metaUrlOk = (() => {
  try { const url = new URL(meta.url); return url.pathname === '/today'; } catch { return false; }
})();
check('meta.url', 'meta', metaUrlOk, meta.url ? `url: ${meta.url}` : 'meta.url missing');
check('meta.title', 'meta', meta.title === 'Today · Factkeep', meta.title ? `title: ${meta.title}` : 'meta.title missing');
const metaViewportOk = meta.width === args.width && meta.height === args.height && meta.deviceScaleFactor === args.scale;
check('meta.viewport', 'meta', metaViewportOk, `meta viewport ${meta.width}x${meta.height} @${meta.deviceScaleFactor}x (expected ${args.width}x${args.height} @${args.scale}x)`);
const readyOk = Number.isFinite(meta.readyMs) && meta.readyMs > 0;
const capturedOk = typeof meta.capturedAt === 'string' && Number.isFinite(Date.parse(meta.capturedAt));
check('meta.capture', 'meta', readyOk && capturedOk, readyOk && capturedOk ? `readyMs=${meta.readyMs}, capturedAt=${meta.capturedAt}` : 'meta.readyMs (>0) or meta.capturedAt (ISO date) missing/invalid');
const expectedPng = [args.width * args.scale, args.height * args.scale];
const pngDimensionsOk = png.ok && png.width === expectedPng[0] && png.height === expectedPng[1];
check('dimensions.png', 'dimensions', pngDimensionsOk, `PNG ${png.width}x${png.height}; expected ${expectedPng[0]}x${expectedPng[1]} (${args.width}x${args.height} CSS @${args.scale}x)`);
const metaPngOk = metaViewportOk && pngDimensionsOk;
check('dimensions.metaMatchesPng', 'dimensions', metaPngOk, `meta ${meta.width}x${meta.height}@${meta.deviceScaleFactor}x -> ${meta.width * meta.deviceScaleFactor}x${meta.height * meta.deviceScaleFactor}px; PNG ${png.width}x${png.height}`);

// --------------------------------------------------------------------------- #
// HTML contract
// --------------------------------------------------------------------------- #
const html = readText(path.join(dir, 'web.html'));
const h = html ?? '';
const count = (pattern, text = h) => (text.match(pattern) ?? []).length;
const shellOk = ['main', 'bar', 'scroll', 'page', 'title'].every((id) => count(new RegExp(`id="${id}"`, 'g')) === 1);
check('html.shell', 'html', Boolean(html) && shellOk, html ? 'main/bar/scroll/page/title ids present once' : 'web.html missing; shell ids not checked');

const barMatch = h.match(/<div id="bar">([\s\S]*?)<\/div>/);
const bar = barMatch ? barMatch[1] : '';
const topbarButtons = TOPBAR_LABELS.map((label) => ({ label, aria: bar.includes(`aria-label="${label}"`), title: bar.includes(`title="${label}"`) }));
const topbarOk = Boolean(barMatch) && topbarButtons.every((item) => item.aria && item.title) && count(/<button/g, bar) === 3;
check('html.topbar.controls', 'html', topbarOk, topbarOk ? 'bar has 3 icon buttons with exact aria-label + title' : `topbar controls missing/incorrect: ${topbarButtons.filter((item) => !item.aria || !item.title).map((item) => item.label).join(', ') || 'bar container or button count'}`);
const navOk = /<nav class="crumbs" aria-label="Where you are">\s*<span aria-current="page"[^>]*>Today<\/span>\s*<\/nav>/.test(bar) && /<span id="saved">Saved<\/span>/.test(bar);
check('html.topbar.nav', 'html', navOk, navOk ? 'crumb nav (Where you are: Today, aria-current) and Saved present' : 'crumb nav or Saved missing');
const heroOk = /<span[^>]*class="pic tone-yellow"[^>]*aria-hidden="true"[^>]*>/.test(h) || /<span[^>]*aria-hidden="true"[^>]*class="pic tone-yellow"[^>]*>/.test(h);
check('html.hero', 'html', heroOk, heroOk ? 'decorative sun tile .pic.tone-yellow is aria-hidden' : 'decorative .pic.tone-yellow/aria-hidden missing');
const headingOk = /<h1 id="title">\s*<bdi>Good morning, Me<\/bdi>\s*<\/h1>/.test(h);
check('html.heading', 'html', headingOk, headingOk ? 'h1#title contains <bdi>Good morning, Me</bdi>' : 'h1#title / greeting heading missing');
const dateOk = count(/<p class="soft">Thursday 31 December<\/p>/g) === 1;
check('html.date', 'html', dateOk, dateOk ? 'date paragraph Thursday 31 December present once' : 'date paragraph missing or duplicated');
const weekGroupOk = /<div class="week" role="group" aria-label="Days">/.test(h);
check('html.week.group', 'html', weekGroupOk, weekGroupOk ? '.week is role=group aria-label=Days' : '.week group missing');
const dayButtons = DAYS.map((day) => {
  const tagMatch = h.match(new RegExp(`<button[^>]*aria-label="${escapeRegex(day.label)}"[^>]*>`));
  const tag = tagMatch ? tagMatch[0] : '';
  const after = tagMatch ? h.slice(tagMatch.index + tag.length) : '';
  const contentOk = new RegExp(`^\\s*<small>${escapeRegex(day.short)}</small>\\s*<b>${escapeRegex(day.number)}</b>`).test(after);
  const pressedOk = tag.includes(`aria-pressed="${day.pressed}"`);
  const nowOk = day.pressed ? /class="[^"]*\bnow\b/.test(tag) : !/class="[^"]*\bnow\b/.test(tag);
  return { label: day.label, found: Boolean(tagMatch), contentOk, pressedOk, nowOk };
});
const dayButtonsOk = dayButtons.every((item) => item.found && item.contentOk && item.pressedOk && item.nowOk)
  && count(/aria-pressed="true"/g) === 1
  && count(/aria-pressed="false"/g) === 7;
check('html.week.buttons', 'html', dayButtonsOk, dayButtonsOk ? '8 day buttons in order with exact labels, abbreviations, numbers; only Thursday pressed + .now' : `day button gaps: ${JSON.stringify(dayButtons.filter((item) => !(item.found && item.contentOk && item.pressedOk && item.nowOk)))}; pressed true=${count(/aria-pressed="true"/g)} false=${count(/aria-pressed="false"/g)}`);

const sectionMatches = [...h.matchAll(/<section class="part" aria-labelledby="([^"]+)">([\s\S]*?)<\/section>/g)];
const sectionsOk = sectionMatches.length === 3 && sectionMatches.every((match, index) => {
  const id = match[1];
  const title = SECTION_TITLES[index];
  return new RegExp(`<h2 id="${escapeRegex(id)}">${escapeRegex(title)}</h2>`).test(match[2]);
});
check('html.sections', 'html', sectionsOk, sectionsOk ? '3 section.part, each aria-labelledby links to its h2 (Nothing waits for you / Your day / Went without you)' : `sections mismatch: found ${sectionMatches.length} section.part; titles: ${JSON.stringify(sectionMatches.map((match) => (match[2].match(/<h2[^>]*>([^<]+)<\/h2>/) ?? [])[1] ?? null))}`);

const waitingOk = count(/<p class="soft">Your agents ask when they need you\.<\/p>/g) === 1;
check('html.section.waiting', 'html', waitingOk, waitingOk ? 'Nothing waits for you / Your agents ask when they need you.' : 'waiting section paragraph missing or duplicated');
const newTaskMatch = h.match(/<button[^>]*aria-haspopup="dialog"[^>]*>[\s\S]*?New task<\/button>/);
const newTaskOk = Boolean(newTaskMatch) && newTaskMatch[0].includes('class="button quiet"');
const plannedOk = count(/<p class="soft">Nothing planned for this week\.<\/p>/g) === 1;
check('html.section.day', 'html', newTaskOk && plannedOk, newTaskOk && plannedOk ? 'Your day: New task button (quiet, aria-haspopup=dialog) + empty-state paragraph' : `Your day gaps: newTask=${newTaskOk} planned=${plannedOk}`);
const everythingMatch = h.match(/<a[^>]*href="\/journal"[^>]*>Everything<\/a>/);
const everythingOk = Boolean(everythingMatch) && everythingMatch[0].includes('class="soft quiet-link"');
const newsOk = /<div class="news">\s*<p class="soft">Nothing new\.<\/p>\s*<\/div>/.test(h);
check('html.section.went', 'html', everythingOk && newsOk, everythingOk && newsOk ? 'Went without you: Everything link to /journal + Nothing new.' : `Went without you gaps: link=${everythingOk} news=${newsOk}`);

const htmlCleanOk = !/id="key"/.test(h) && !/\bSign in\b/.test(h) && !/\bOpening\b/.test(h);
check('html.clean', 'html', Boolean(html) && htmlCleanOk, htmlCleanOk ? 'no sign-in form / Opening placeholder in captured HTML' : 'captured HTML looks pre-auth or mid-load (id="key", Sign in, or Opening found)');

// --------------------------------------------------------------------------- #
// ARIA contract
// --------------------------------------------------------------------------- #
const aria = readText(path.join(dir, 'web.aria.txt'));
const ariaLines = aria ? aria.split(/\r?\n/).map((line) => line.trim()) : [];
const requiredAriaLines = [
  '- main:',
  ...TOPBAR_LABELS.map((label) => `- button "${label}"`),
  '- navigation "Where you are": Today',
  '- heading "Good morning, Me" [level=1]',
  '- paragraph: Thursday 31 December',
  '- group "Days":',
  ...DAYS.map((day) => `- button "${day.label}"${day.pressed ? ' [pressed]' : ''}: ${day.short} ${day.number}`),
  '- region "Nothing waits for you":',
  '- heading "Nothing waits for you" [level=2]',
  '- paragraph: Your agents ask when they need you.',
  '- region "Your day":',
  '- heading "Your day" [level=2]',
  '- button "New task"',
  '- paragraph: Nothing planned for this week.',
  '- region "Went without you":',
  '- heading "Went without you" [level=2]',
  '- link "Everything":',
  '- /url: /journal',
  '- paragraph: Nothing new.',
];
const missingAria = requiredAriaLines.filter((line) => !ariaLines.includes(line));
check('aria.lines.required', 'aria', aria !== null && missingAria.length === 0, aria === null ? 'web.aria.txt missing' : missingAria.length === 0 ? `${requiredAriaLines.length} required ARIA lines present` : `missing ARIA lines: ${missingAria.join(' | ')}`);
const ariaCounts = {
  status: ariaLines.filter((line) => line === '- status').length,
  buttons: ariaLines.filter((line) => line.startsWith('- button "')).length,
  links: ariaLines.filter((line) => line.startsWith('- link "')).length,
  regions: ariaLines.filter((line) => line.startsWith('- region "')).length,
  headings: ariaLines.filter((line) => line.startsWith('- heading "')).length,
  pressed: ariaLines.filter((line) => line.includes('[pressed]')).length,
};
const ariaCountsOk = ariaCounts.status === 2 && ariaCounts.buttons === 12 && ariaCounts.links === 1 && ariaCounts.regions === 3 && ariaCounts.headings === 4 && ariaCounts.pressed === 1;
check('aria.counts', 'aria', ariaCountsOk, `status=${ariaCounts.status}/2 buttons=${ariaCounts.buttons}/12 links=${ariaCounts.links}/1 regions=${ariaCounts.regions}/3 headings=${ariaCounts.headings}/4 pressed=${ariaCounts.pressed}/1`);

// --------------------------------------------------------------------------- #
// Text contract
// --------------------------------------------------------------------------- #
const text = readText(path.join(dir, 'web.txt'));
const txt = text ?? '';
const missingText = VISIBLE_TEXT.filter((label) => !txt.includes(label));
check('text.labels', 'text', text !== null && missingText.length === 0, text === null ? 'web.txt missing' : missingText.length === 0 ? `${VISIBLE_TEXT.length} visible labels present` : `missing visible text: ${missingText.join(' | ')}`);
const textOrder = ['Good morning, Me', 'Thursday 31 December', 'Nothing waits for you', 'Your day', 'Went without you'].map((label) => txt.indexOf(label));
const textOrderOk = textOrder.every((index) => index >= 0) && textOrder.every((index, position) => position === 0 || textOrder[position - 1] < index);
check('text.order', 'text', textOrderOk, textOrderOk ? 'greeting -> date -> waiting -> day -> went without you order holds' : `visible text order wrong: ${JSON.stringify(textOrder)}`);
const missingDayText = DAYS.filter((day) => !new RegExp(`(?:^|\\n)${escapeRegex(day.short)}\\n${escapeRegex(day.number)}(?:\\n|$)`).test(txt)).map((day) => `${day.short} ${day.number}`);
check('text.days', 'text', missingDayText.length === 0, missingDayText.length === 0 ? '8 day abbreviation/number pairs present in order' : `missing day pairs in web.txt: ${missingDayText.join(', ')}`);
const textCleanOk = !/\bOpening\b/.test(txt) && !/\bSign in\b/.test(txt);
check('text.clean', 'text', Boolean(text) && textCleanOk, textCleanOk ? 'no sign-in or Opening placeholder in visible text' : 'visible text looks pre-auth or mid-load');

// --------------------------------------------------------------------------- #
// Styles contract (web.styles.json)
// --------------------------------------------------------------------------- #
const stylesRead = readJson(path.join(dir, OPTIONAL_STYLES));
if (!stylesRead.ok && !stylesRequired) {
  check('styles.parse', 'styles', true, `skipped: ${OPTIONAL_STYLES} absent (allowed)`);
  check('styles.selectors', 'styles', true, 'skipped: no styles file');
  check('styles.tokens', 'styles', true, 'skipped: no styles file');
} else {
  const stylesOk = check('styles.parse', 'styles', stylesRead.ok, stylesRead.ok ? `${OPTIONAL_STYLES} parses` : `${OPTIONAL_STYLES}: ${stylesRead.error}`);
  const styles = stylesOk ? stylesRead.value : {};
  const badSelectors = STYLE_SELECTORS.filter((selector) => {
    const entry = styles[selector];
    return !entry || !Array.isArray(entry.rect) || entry.rect.length !== 4 || !entry.rect.every((value) => Number.isFinite(value));
  });
  check('styles.selectors', 'styles', stylesOk && badSelectors.length === 0, badSelectors.length === 0 ? `${STYLE_SELECTORS.length} selectors present with 4-number rects` : `missing/bad style selectors: ${badSelectors.join(', ')}`);
  const nowBg = styles['.week button.now']?.bg;
  const titleWeight = styles['#title']?.fontWeight;
  const tokenPanelsOk = stylesOk && nowBg === 'rgb(237, 235, 232)' && titleWeight === '700';
  check('styles.tokens', 'styles', tokenPanelsOk, tokenPanelsOk ? 'pressed day bg rgb(237, 235, 232) and #title weight 700 match reference measurements' : `style token mismatch: .week button.now bg=${nowBg}, #title fontWeight=${titleWeight}`);
}

// --------------------------------------------------------------------------- #
// Cross-file consistency
// --------------------------------------------------------------------------- #
const crossLabels = ['Good morning, Me', 'Thursday 31 December', 'Nothing waits for you', 'Your agents ask when they need you.', 'Your day', 'New task', 'Nothing planned for this week.', 'Went without you', 'Everything', 'Nothing new.'];
const missingCross = crossLabels.filter((label) => !h.includes(label) || !ariaLines.some((line) => line.includes(label)) || !txt.includes(label));
check('consistency.labels', 'consistency', missingCross.length === 0, missingCross.length === 0 ? `${crossLabels.length} key labels appear in HTML, ARIA and visible text` : `labels missing from at least one asset: ${missingCross.join(' | ')}`);

// --------------------------------------------------------------------------- #
// Spec cross-check (optional; the reference gate itself does not read native code)
// --------------------------------------------------------------------------- #
if (specPath) {
  const specRead = readJson(specPath);
  const specOk = check('spec.parse', 'spec', specRead.ok, specRead.ok ? `spec parses: ${display(specPath)}` : `spec: ${specRead.error}`);
  if (specOk) {
    const spec = specRead.value;
    const declared = spec.reference ?? {};
    const referenced = ['capture', 'html', 'aria', 'text', 'styles'].map((key) => declared[key]).filter(Boolean);
    const missingRefs = referenced.filter((relative) => { try { return !fs.statSync(path.join(root, relative)).isFile(); } catch { return true; } });
    check('spec.reference', 'spec', referenced.length >= 5 && missingRefs.length === 0, missingRefs.length === 0 ? `${referenced.length} spec reference paths exist` : `spec reference paths missing: ${missingRefs.join(', ')}`);
    const provenance = Array.isArray(spec.provenance) ? spec.provenance : [];
    const provenanceLabels = provenance.filter((item) => item.role !== 'decorative' && item.label).map((item) => item.label);
    const notInAria = provenanceLabels.filter((label) => !ariaLines.some((line) => line.includes(label)));
    check('spec.provenance', 'spec', provenance.length >= 10 && notInAria.length === 0, notInAria.length === 0 ? `${provenanceLabels.length} non-decorative provenance labels appear in ARIA` : `provenance labels not found in ARIA: ${notInAria.join(', ')}`);
  }
} else {
  check('spec.skipped', 'spec', true, 'spec cross-check skipped (--no-spec)');
}

// --------------------------------------------------------------------------- #
// Report
// --------------------------------------------------------------------------- #
const groups = {};
for (const entry of checks) {
  const group = (groups[entry.group] ??= { passed: 0, failed: 0 });
  if (entry.ok) group.passed += 1; else group.failed += 1;
}
const report = {
  tool: TOOL,
  version: VERSION,
  kind: 'reference-contract',
  note: 'CANDIDATE drop-in for mobile/harness/check-reference.mjs; reference-side only, never reads native code.',
  generatedAt: new Date().toISOString(),
  ok: failed === 0,
  referenceDir: display(dir),
  spec: specPath ? display(specPath) : null,
  expected: { viewport: { width: args.width, height: args.height, scale: args.scale }, png: expectedPng, stylesRequired },
  dimensions: { png: png.ok ? [png.width, png.height] : null, meta: { width: meta.width ?? null, height: meta.height ?? null, deviceScaleFactor: meta.deviceScaleFactor ?? null }, expectedPng },
  meta,
  files: fileInfo,
  summary: { checks: checks.length, passed: checks.length - failed, failed, groups },
  checks,
  gaps: checks.filter((entry) => !entry.ok).map((entry) => `${entry.id}: ${entry.detail}`),
};
const serialized = `${JSON.stringify(report, null, 2)}\n`;
if (args.jsonOut) {
  const out = path.isAbsolute(args.jsonOut) ? args.jsonOut : path.join(root, args.jsonOut);
  fs.mkdirSync(path.dirname(out), { recursive: true });
  fs.writeFileSync(out, serialized);
}
process.stdout.write(serialized);
process.exit(failed === 0 ? 0 : 1);
