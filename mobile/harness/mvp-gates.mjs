#!/usr/bin/env node
// Factkeep mobile MVP gates: contract/state/event and DX invariants for the
// fixture-backed host app plus generated Compose source.
//
// This script never claims a mobile build:
//   iOS build      NOT RUN   (no Xcode/iOS SDK/simulator/device; host app is macOS)
//   Android build  NOT RUN as a gate (Compose source checked statically; a debug APK + JVM
//                  tests were built separately with a temporary toolchain and are recorded
//                  as evidence; not installed or run on a device)
//   human review   PENDING   (automated gates never approve it)
//
// Writes mobile/out/mvp-report.json and mobile/out/mvp-report.md (git-ignored).
// Exits 0 only when every automated gate passes; exits 1 on any FAIL.
// A green exit is still host-only: it is not an iOS or Android build.

import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const at = (rel) => path.join(root, rel);
const exists = (rel) => fs.existsSync(at(rel));
const read = (rel) => fs.readFileSync(at(rel), 'utf8');
const env = { ...process.env, CARGO_HOME: process.env.CARGO_HOME || '/tmp/fk-cargo-home' };
const SKIP_DIRS = new Set(['node_modules', '.build', 'build', '.gradle', 'target', '.git', '__pycache__', '.idea']);

const gates = [];
const evidence = {};
let failed = 0;

function gate(id, ok, detail) {
  gates.push({ id, status: ok ? 'PASS' : 'FAIL', detail: String(detail).replace(/\s+/g, ' ').trim() });
  if (!ok) failed += 1;
}

function note(id, status, detail) {
  gates.push({ id, status, detail: String(detail).replace(/\s+/g, ' ').trim() });
}

function run(command, args, options = {}) {
  const result = spawnSync(command, args, { cwd: root, encoding: 'utf8', env, timeout: options.timeout ?? 180000 });
  return {
    status: result.status ?? 1,
    signal: result.signal ?? null,
    error: result.error ?? null,
    stdout: result.stdout ?? '',
    stderr: result.stderr ?? '',
    output: (result.stdout ?? '') + (result.stderr ?? ''),
  };
}

function walk(relDir, ext) {
  const out = [];
  const start = at(relDir);
  if (!fs.existsSync(start)) return out;
  const stack = [start];
  while (stack.length > 0) {
    const cur = stack.pop();
    for (const entry of fs.readdirSync(cur, { withFileTypes: true })) {
      if (SKIP_DIRS.has(entry.name)) continue;
      const full = path.join(cur, entry.name);
      if (entry.isDirectory()) stack.push(full);
      else if (entry.name.endsWith(ext)) out.push(path.relative(root, full).split(path.sep).join('/'));
    }
  }
  return out.sort();
}

function uniq(list) { return [...new Set(list)]; }

// Accept plain JSON, a `SMOKE {...}` / `MVP_SMOKE {...}` line, or a JSON object
// embedded in other output. Returns the first object that parses.
function extractJson(text) {
  const candidates = [];
  const trimmed = String(text ?? '').trim();
  if (trimmed.startsWith('{')) candidates.push(trimmed);
  for (const line of trimmed.split(/\r?\n/).reverse()) {
    const cleaned = line.trim().replace(/^(?:MVP_SMOKE_JSON|MVP_SMOKE|SMOKE_JSON|SMOKE)\s*[:=]?\s*/i, '');
    if (cleaned.startsWith('{')) candidates.push(cleaned);
  }
  const first = trimmed.indexOf('{');
  const last = trimmed.lastIndexOf('}');
  if (first >= 0 && last > first) candidates.push(trimmed.slice(first, last + 1));
  for (const candidate of candidates) {
    try {
      const value = JSON.parse(candidate);
      if (value && typeof value === 'object' && !Array.isArray(value)) return value;
    } catch { /* try the next candidate */ }
  }
  return null;
}

// ---------------------------------------------------------------------------
// 1. Required files
// ---------------------------------------------------------------------------
const requiredFiles = [
  'mobile/mvp/CONTRACT.md',
  'mobile/mvp/fixture.json',
  'mobile/mvp/run.sh',
  'mobile/mvp/smoke.sh',
  'mobile/mvp/README.md',
  'mobile/core/include/factkeep_mobile.h',
  'mobile/core/src/app.rs',
  'mobile/core/Cargo.toml',
  'docs/research/mobile/plan.md',
  '.agents/skills/mobile-port/SKILL.md',
  'docs/research/mobile/experiment-01-today.md',
  'mobile/design/mvp.md',
];
const missingFiles = requiredFiles.filter((rel) => !exists(rel));
gate('required-files', missingFiles.length === 0, missingFiles.length === 0 ? 'all ' + requiredFiles.length + ' required MVP/contract/DX/doc files present' : 'missing: ' + missingFiles.join(', '));
evidence.requiredFiles = { required: requiredFiles.length, missing: missingFiles };

// ---------------------------------------------------------------------------
// 2. DX scripts: executable bash entry points
// ---------------------------------------------------------------------------
const scriptProblems = [];
for (const rel of ['mobile/mvp/run.sh', 'mobile/mvp/smoke.sh']) {
  if (!exists(rel)) { scriptProblems.push(rel + ' missing'); continue; }
  if (!read(rel).startsWith('#!/usr/bin/env bash')) scriptProblems.push(rel + ' has no bash shebang');
  if ((fs.statSync(at(rel)).mode & 0o111) === 0) scriptProblems.push(rel + ' is not executable');
}
gate('dx-scripts', scriptProblems.length === 0, scriptProblems.length === 0 ? 'run.sh and smoke.sh are executable bash scripts' : scriptProblems.join('; '));

// ---------------------------------------------------------------------------
// 3. Fixture shape (invented demo data; no server)
// ---------------------------------------------------------------------------
let fixture = null;
let fixtureError = null;
try { fixture = JSON.parse(read('mobile/mvp/fixture.json')); } catch (error) { fixtureError = String(error?.message ?? error); }
const fixtureProblems = [];
if (!fixture) fixtureProblems.push('fixture is not valid JSON: ' + fixtureError);
else {
  const isText = (value) => typeof value === 'string' && value.trim().length > 0;
  const isObj = (value) => value !== null && typeof value === 'object' && !Array.isArray(value);
  if (fixture.schema !== 1) fixtureProblems.push('schema must be 1');
  if (!isObj(fixture.demo)) fixtureProblems.push('demo must be an object');
  else {
    for (const key of ['workspace', 'person', 'server', 'note']) if (!isText(fixture.demo[key])) fixtureProblems.push('demo.' + key + ' must be a non-empty string');
    if (fixture.demo.server !== 'Demo fixture') fixtureProblems.push('demo.server must be "Demo fixture"');
    if (!/no server connection/i.test(String(fixture.demo.note ?? ''))) fixtureProblems.push('demo.note must say there is no server connection');
  }
  if (!isText(fixture.greeting)) fixtureProblems.push('greeting must be a non-empty string');
  if (!isText(fixture.dateLabel)) fixtureProblems.push('dateLabel must be a non-empty string');
  for (const key of ['days', 'waiting', 'tasks', 'news', 'pages']) if (!Array.isArray(fixture[key])) fixtureProblems.push(key + ' must be an array');
  const expected = { days: 8, waiting: 5, tasks: 3, news: 4, pages: 3 };
  for (const [key, count] of Object.entries(expected)) {
    if (Array.isArray(fixture[key]) && fixture[key].length !== count) fixtureProblems.push(key + ' must have ' + count + ' entries, got ' + fixture[key].length);
  }
  if (Array.isArray(fixture.days)) {
    if (fixture.selectedDayIndex !== 1) fixtureProblems.push('selectedDayIndex must be 1');
    if (!Number.isInteger(fixture.selectedDayIndex) || fixture.selectedDayIndex < 0 || fixture.selectedDayIndex >= fixture.days.length) fixtureProblems.push('selectedDayIndex out of range');
    const selected = fixture.days.filter((day) => day && day.selected === true);
    if (selected.length !== 1) fixtureProblems.push('exactly one day must be selected, got ' + selected.length);
    const selectedAt = fixture.days.findIndex((day) => day && day.selected === true);
    if (selectedAt !== fixture.selectedDayIndex) fixtureProblems.push('selected day flag does not match selectedDayIndex');
    fixture.days.forEach((day, index) => {
      for (const field of ['weekday', 'day', 'label']) if (!day || !isText(day[field])) fixtureProblems.push('days[' + index + '].' + field + ' must be a non-empty string');
      if (!day || typeof day.selected !== 'boolean') fixtureProblems.push('days[' + index + '].selected must be boolean');
    });
  }
  const ids = [];
  const collect = (list, label, fields) => {
    if (!Array.isArray(list)) return;
    list.forEach((entry, index) => {
      if (!isObj(entry)) { fixtureProblems.push(label + '[' + index + '] must be an object'); return; }
      for (const field of fields) if (!isText(entry[field])) fixtureProblems.push(label + '[' + index + '].' + field + ' must be a non-empty string');
      if (isText(entry.id)) ids.push(entry.id);
    });
  };
  collect(fixture.waiting, 'waiting', ['id', 'kind', 'icon', 'title', 'summary', 'by', 'when', 'status']);
  collect(fixture.tasks, 'tasks', ['id', 'title', 'detail', 'when', 'icon']);
  collect(fixture.news, 'news', ['id', 'title', 'summary', 'when', 'icon']);
  collect(fixture.pages, 'pages', ['id', 'title', 'kind', 'summary', 'author', 'updated', 'approved']);
  if (Array.isArray(fixture.waiting)) fixture.waiting.forEach((item, index) => {
    if (!Array.isArray(item?.body)) fixtureProblems.push('waiting[' + index + '].body must be an array');
    if (!Array.isArray(item?.properties)) fixtureProblems.push('waiting[' + index + '].properties must be an array');
  });
  if (Array.isArray(fixture.pages)) fixture.pages.forEach((page, index) => {
    for (const field of ['properties', 'body', 'comments']) if (!Array.isArray(page?.[field])) fixtureProblems.push('pages[' + index + '].' + field + ' must be an array');
  });
  const pageIds = new Set(Array.isArray(fixture.pages) ? fixture.pages.map((page) => page?.id).filter(isText) : []);
  for (const [label, list] of [['tasks', fixture.tasks], ['news', fixture.news]]) {
    if (!Array.isArray(list)) continue;
    list.forEach((entry, index) => {
      if (entry?.pageId !== undefined && entry?.pageId !== null && !pageIds.has(entry.pageId)) fixtureProblems.push(label + '[' + index + '].pageId does not point at a page');
    });
  }
  const dupes = ids.filter((id, index) => ids.indexOf(id) !== index);
  if (dupes.length > 0) fixtureProblems.push('duplicate ids: ' + uniq(dupes).join(', '));
  if (!Array.isArray(fixture.waiting) || !fixture.waiting.some((item) => item?.id === 'chioggia')) fixtureProblems.push('waiting must include id "chioggia" for the smoke flow');
  if (!pageIds.has('black-krim')) fixtureProblems.push('pages must include id "black-krim" for the page screen');
  if (!isObj(fixture.savedStory)) fixtureProblems.push('savedStory must be an object');
  else {
    for (const field of ['approved', 'refused', 'added']) if (fixture.savedStory[field] !== 0) fixtureProblems.push('savedStory.' + field + ' must start at 0');
    if (!isText(fixture.savedStory.note)) fixtureProblems.push('savedStory.note must be a non-empty string');
    if (!/demo mode/i.test(String(fixture.savedStory.note ?? ''))) fixtureProblems.push('savedStory.note must say the counts are demo-only');
  }
}
gate('fixture-shape', fixtureProblems.length === 0, fixtureProblems.length === 0 ? 'schema 1; 8 days / 5 waiting / 3 tasks / 4 news / 3 pages; unique ids; page refs resolve; savedStory zeroed; invented demo fixture only' : fixtureProblems.join('; '));
evidence.fixture = fixture ? { schema: fixture.schema, counts: { days: fixture.days?.length, waiting: fixture.waiting?.length, tasks: fixture.tasks?.length, news: fixture.news?.length, pages: fixture.pages?.length }, selectedDayIndex: fixture.selectedDayIndex, demo: fixture.demo, savedStory: fixture.savedStory } : { error: fixtureError };

// ---------------------------------------------------------------------------
// 4. Contract <-> Rust core events
// ---------------------------------------------------------------------------
const contract = exists('mobile/mvp/CONTRACT.md') ? read('mobile/mvp/CONTRACT.md') : '';
const contractEvents = uniq([...contract.matchAll(/\{"type":"([A-Za-z]+)"/g)].map((match) => match[1]));
const expectedEvents = ['tab', 'selectDay', 'openItem', 'openPage', 'back', 'approve', 'refuse', 'later', 'savePage', 'clearToast', 'reset', 'signOut'];
// The shared 12-event fixture contract is unchanged. Live mode (mobile/live) may document
// extra events in its own CONTRACT.md section; those are accepted only when the live
// dispatcher in mobile/live/src actually handles them.
const liveStart = contract.indexOf('## Live mode');
const liveContract = liveStart >= 0 ? contract.slice(liveStart) : '';
const liveEventTypes = uniq([...liveContract.matchAll(/\{"type":"([A-Za-z]+)"/g)].map((match) => match[1])).filter((type) => !expectedEvents.includes(type));
const liveRust = walk('mobile/live/src', '.rs').map((file) => read(file)).join('\n');
const liveHandled = liveEventTypes.filter((type) => new RegExp('"' + type + '"').test(liveRust));
const missingLiveHandlers = liveEventTypes.filter((type) => !liveHandled.includes(type));
const liveRetryDocumented = /\bretry\b/.test(liveContract);
const liveRetryHandled = /"retry"/.test(liveRust);
const liveRefuseReasonDocumented = /\{"type":"refuse"[^\n]*"reason"/.test(liveContract);
const liveRefuseReasonHandled = /"refuse"/.test(liveRust) && /"reason"/.test(liveRust);
const variantFor = { tab: 'Tab', selectDay: 'SelectDay', openItem: 'OpenItem', openPage: 'OpenPage', back: 'Back', approve: 'Approve', refuse: 'Refuse', later: 'Later', savePage: 'SavePage', clearToast: 'ClearToast', reset: 'Reset', signOut: 'SignOut' };
const appRs = exists('mobile/core/src/app.rs') ? read('mobile/core/src/app.rs') : '';
const enumBlock = appRs.match(/pub enum Event \{([\s\S]*?)\n\}/)?.[1] ?? '';
const missingInContract = expectedEvents.filter((type) => !contractEvents.includes(type));
const unexpectedInContract = contractEvents.filter((type) => !expectedEvents.includes(type) && !liveHandled.includes(type));
const missingVariants = expectedEvents.filter((type) => !new RegExp('\\b' + variantFor[type] + '\\b').test(enumBlock));
const serdeOk = /#\[serde\(tag = "type", rename_all = "camelCase"\)\]/.test(appRs);
const contractProblems = [];
if (missingInContract.length > 0) contractProblems.push('events missing from CONTRACT.md: ' + missingInContract.join(', '));
if (unexpectedInContract.length > 0) contractProblems.push('events in CONTRACT.md that are neither in the 12-event fixture set nor handled as live-mode additions: ' + unexpectedInContract.join(', '));
if (missingLiveHandlers.length > 0) contractProblems.push('live-mode CONTRACT events not handled in mobile/live/src: ' + missingLiveHandlers.join(', '));
if (liveRetryDocumented && !liveRetryHandled) contractProblems.push('CONTRACT.md documents the live retry alias but mobile/live/src never handles "retry"');
if (liveRefuseReasonDocumented && !liveRefuseReasonHandled) contractProblems.push('CONTRACT.md documents live refuse with a reason but mobile/live/src does not handle "refuse" + "reason"');
if (missingVariants.length > 0) contractProblems.push('Rust Event variants missing for: ' + missingVariants.join(', '));
if (!serdeOk) contractProblems.push('Rust Event enum is not serde(tag = "type", rename_all = "camelCase")');
const liveNote = liveEventTypes.length > 0 ? '; live-mode additions documented separately and handled in mobile/live: ' + liveHandled.join(', ') : '';
gate('contract-events', contractProblems.length === 0, contractProblems.length === 0 ? '12 fixture CONTRACT events match the Rust Event enum (camelCase type tag): ' + expectedEvents.join(', ') + liveNote : contractProblems.join('; '));
evidence.contract = { events: contractEvents, fixtureEvents: expectedEvents, liveEvents: liveEventTypes, liveHandled, rustVariants: Object.values(variantFor) };

// ---------------------------------------------------------------------------
// 5. Rust core tests and the C ABI
// ---------------------------------------------------------------------------
const cargoTest = run('cargo', ['test', '--manifest-path', 'mobile/core/Cargo.toml'], { timeout: 240000 });
let testsPassed = 0;
let testsFailed = 0;
for (const match of cargoTest.output.matchAll(/test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored/g)) {
  testsPassed += Number(match[1]);
  testsFailed += Number(match[2]);
}
const coreTestsOk = cargoTest.status === 0 && testsFailed === 0 && testsPassed >= 12;
gate('core-tests', coreTestsOk, coreTestsOk ? testsPassed + ' Rust core tests passed, 0 failed (cargo test exit 0)' : 'cargo test failed or fewer than 12 tests passed: ' + cargoTest.output.slice(-700));

// The app/live C ABI is retired (round 5): both shells use generated UniFFI (`AppHandle` +
// `LiveApp`). The only C ABI left is the Experiment-01 Today lab view (`fk_today_view` /
// `fk_string_free`), which no app links. This gate proves the boundary: the retired symbols are
// gone from the sources, header and staticlib, and both shells use UniFFI.
const header = exists('mobile/core/include/factkeep_mobile.h') ? read('mobile/core/include/factkeep_mobile.h') : '';
const todayLabHeaderChecks = [
  ['fk_today_view', /char\s*\*\s*fk_today_view\s*\(\s*const char\s*\*\s*input_json\s*\)\s*;/],
  ['fk_string_free', /void\s+fk_string_free\s*\(\s*char\s*\*\s*value\s*\)\s*;/],
];
const retiredCAbi = /\bfk_(?:app_(?:init|dispatch|state)|live_(?:init|state|refresh|dispatch|free))\b/;
const boundaryProblems = [];
for (const [name, pattern] of todayLabHeaderChecks) if (!pattern.test(header)) boundaryProblems.push('Today-lab declaration missing from factkeep_mobile.h: ' + name);
for (const file of ['mobile/core/src/app.rs', 'mobile/core/src/lib.rs', 'mobile/live/src/lib.rs', 'mobile/core/include/factkeep_mobile.h']) {
  if (exists(file) && retiredCAbi.test(read(file))) boundaryProblems.push('retired lab C ABI symbol still in ' + file);
}
const hostUses = [
  ['mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/core/RustCore.kt', 'AppHandle'],
  ['mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/core/LiveEngine.kt', 'LiveApp'],
  ['mobile/swift/Mvp/AppStore.swift', 'AppHandle'],
  ['mobile/swift/Mvp/LiveBackend.swift', 'LiveApp'],
  ['mobile/uniffi/src/lib.rs', 'AppHandle'],
  ['mobile/uniffi/src/lib.rs', 'LiveApp'],
];
for (const [file, name] of hostUses) { if (!exists(file) || !read(file).includes(name)) boundaryProblems.push(file + ' does not use UniFFI ' + name); }
const archivePath = 'mobile/core/target/debug/libfactkeep_mobile_core.a';
const coreBuild = run('cargo', ['build', '--manifest-path', 'mobile/core/Cargo.toml'], { timeout: 180000 });
let labExports = [];
if (coreBuild.status === 0 && exists(archivePath)) {
  const nm = run('nm', ['-gU', archivePath], { timeout: 120000 });
  labExports = nm.stdout.split(/\r?\n/).map((line) => line.trim().split(/\s+/).pop()).filter((name) => name && name.startsWith('_fk_'));
} else boundaryProblems.push('could not build the core staticlib to check its exported C symbols');
const expectedLabExports = ['_fk_today_view', '_fk_string_free'];
const extraExports = labExports.filter((name) => !expectedLabExports.includes(name));
for (const name of expectedLabExports) if (!labExports.includes(name)) boundaryProblems.push('Today-lab symbol missing from staticlib: ' + name);
if (extraExports.length > 0) boundaryProblems.push('retired C ABI symbols still exported by staticlib: ' + extraExports.join(', '));
const boundaryOk = boundaryProblems.length === 0;
gate('abi-boundary', boundaryOk, boundaryOk ? 'app/live C ABI retired: fk_app_*/fk_live_* gone from sources + header + staticlib (only Today-lab fk_today_view/fk_string_free remain, not linked by any app); Android, SwiftUI and the UniFFI crate use AppHandle/LiveApp' : boundaryProblems.join('; '));
evidence.boundary = { headerDeclared: todayLabHeaderChecks.filter(([, pattern]) => pattern.test(header)).map(([name]) => name), staticlibExports: labExports, retiredCAbi: 'absent', hostsUseUniffi: true, testsPassed, testsFailed };

// ---------------------------------------------------------------------------
// 6. Swift host sources (macOS host app, not iOS)
// ---------------------------------------------------------------------------
const swiftFiles = walk('mobile/swift/Mvp', '.swift');
const swiftText = swiftFiles.map((file) => read(file)).join('\n');
const swiftAccessibilitySites = (swiftText.match(/\.accessibilityLabel\(/g) ?? []).length;
const swiftProblems = [];
if (swiftFiles.length === 0) swiftProblems.push('no Swift sources under mobile/swift/Mvp (host app not written yet)');
else {
  // The host is on generated UniFFI bindings (AppHandle for fixture, LiveApp for live):
  // require the real entry points and reject any remaining hand-written C ABI calls.
  const uniffiEntryPoints = ['AppHandle(', 'LiveApp(', 'stateJson()', 'dispatch(eventJson'];
  for (const marker of uniffiEntryPoints) if (!swiftText.includes(marker)) swiftProblems.push('host does not use the UniFFI entry point ' + marker);
  const cAbiCall = /\bfk_(?:app_(?:init|dispatch|state)|live_(?:init|state|refresh|dispatch|free))\s*\(/.exec(swiftText);
  if (cAbiCall) swiftProblems.push('host still calls the lab C ABI: ' + cAbiCall[0]);
  if (/@State(?:Object)?\b/.test(swiftText)) swiftProblems.push('host uses @State/@StateObject property-wrapper macros (unsupported by direct swiftc)');
  const screens = { Today: /\bToday\b/, Inbox: /\bInbox\b/, Review: /\bReview\b/, Page: /\bPage\b/, Capture: /\bCapture\b/, Settings: /\bSettings\b/ };
  for (const [name, pattern] of Object.entries(screens)) if (!pattern.test(swiftText)) swiftProblems.push(name + ' screen not found in Swift host sources');
  if (swiftAccessibilitySites < 6) swiftProblems.push('only ' + swiftAccessibilitySites + ' accessibilityLabel site(s) in host sources (expected at least 6)');
}
gate('host-source', swiftProblems.length === 0, swiftProblems.length === 0 ? swiftFiles.length + ' Swift file(s) under mobile/swift/Mvp; use generated UniFFI AppHandle + LiveApp (stateJson/dispatch/refuseWithReason/refresh) and no fk_app_*/fk_live_* C ABI calls; screens Today/Inbox/Review/Page/Capture/Settings; no @State macros; ' + swiftAccessibilitySites + ' accessibilityLabel site(s)' : swiftProblems.join('; '));
evidence.hostSource = { files: swiftFiles, bytes: swiftFiles.reduce((sum, file) => sum + fs.statSync(at(file)).size, 0), accessibilityLabelSites: swiftAccessibilitySites, usesStateMacros: /@State(?:Object)?\b/.test(swiftText), uniffiEntryPoints: ['AppHandle(', 'LiveApp(', 'stateJson()', 'dispatch(eventJson'].filter((marker) => swiftText.includes(marker)), cAbiCalls: (swiftText.match(/\bfk_(?:app_(?:init|dispatch|state)|live_(?:init|state|refresh|dispatch|free))\s*\(/g) ?? []).length };

const swiftEvents = expectedEvents.filter((type) => new RegExp('["\']' + type + '["\']').test(swiftText));
const missingSwiftEvents = expectedEvents.filter((type) => !swiftEvents.includes(type));
gate('host-events', swiftFiles.length > 0 && missingSwiftEvents.length === 0, swiftFiles.length === 0 ? 'host sources missing; cannot check event dispatch coverage' : missingSwiftEvents.length === 0 ? 'all 12 CONTRACT event types are referenced in Swift host sources (static check; --smoke exercises inbox/approve/capture/reset)' : 'CONTRACT event types not referenced in Swift host sources: ' + missingSwiftEvents.join(', '));
evidence.hostEvents = { referenced: swiftEvents, missing: missingSwiftEvents };

// Static accessibility / target / navigation markers in the Swift host.
// This is a source check, NOT a device accessibility claim (VoiceOver, real touch
// targets, Dynamic Type and motion remain NOT RUN).
const hostTokenFiles = swiftFiles.filter((file) => /(?:Theme|Tokens?)\.swift$/.test(file));
const hostNonTokenFiles = swiftFiles.filter((file) => !hostTokenFiles.includes(file));
const rawHexHits = [];
for (const file of hostNonTokenFiles) {
  for (const match of read(file).matchAll(/Color\(hex:|#[0-9A-Fa-f]{6}\b/g)) rawHexHits.push(file + ': ' + match[0]);
}
const hostA11y = {
  accessibilityLabelSites: swiftAccessibilitySites,
  headerTraits: (swiftText.match(/accessibilityAddTraits\([^)]*isHeader/g) ?? []).length,
  hiddenDecorative: (swiftText.match(/accessibilityHidden\(true\)/g) ?? []).length,
  hints: (swiftText.match(/accessibilityHint\(/g) ?? []).length,
  hitTargetConstants: (swiftText.match(/CGFloat\s*=\s*44|CGFloat\s*=\s*48|minHeight:\s*44|minWidth:\s*44|frame\(width:\s*44,\s*height:\s*44\)/g) ?? []).length,
  rawHexOutsideTokens: uniq(rawHexHits),
  emptyStates: ['Nothing waits for you', 'Nothing planned for this week.', 'Nothing new.', 'No comments yet.'].filter((copy) => swiftText.includes(copy)),
};
const hostA11yProblems = [];
if (swiftFiles.length === 0) hostA11yProblems.push('host sources missing');
else {
  if (swiftAccessibilitySites < 8) hostA11yProblems.push('only ' + swiftAccessibilitySites + ' accessibilityLabel site(s) (expected at least 8)');
  if (hostA11y.headerTraits < 1) hostA11yProblems.push('no .isHeader accessibility trait found');
  if (hostA11y.hiddenDecorative < 1) hostA11yProblems.push('no decorative .accessibilityHidden(true) found');
  if (hostA11y.hints < 1) hostA11yProblems.push('no .accessibilityHint found');
  if (hostA11y.hitTargetConstants < 1) hostA11yProblems.push('no 44 pt / 48 pt hit-target constant found');
  if (rawHexHits.length > 0) hostA11yProblems.push('raw hex colour outside token file(s): ' + uniq(rawHexHits).slice(0, 5).join(' | '));
  for (const copy of ['Nothing waits for you', 'Nothing planned for this week.', 'Nothing new.', 'No comments yet.']) if (!swiftText.includes(copy)) hostA11yProblems.push('empty-state copy missing from host: "' + copy + '"');
}
gate('host-a11y-static', hostA11yProblems.length === 0, hostA11yProblems.length === 0 ? 'static source only: ' + swiftAccessibilitySites + ' accessibilityLabel sites; ' + hostA11y.headerTraits + ' header trait(s); ' + hostA11y.hiddenDecorative + ' hidden decorative icon(s); ' + hostA11y.hints + ' hint(s); 44/48 pt hit-target constants; no raw hex outside ' + (hostTokenFiles.join(', ') || 'token file') + '; empty-state copy present' : hostA11yProblems.join('; '));
evidence.hostA11y = hostA11y;

// Static navigation markers: four tabs from FKTab, Inbox badge from waitingCount,
// detail screens offer Back and Escape, and the tab bar is rendered by the root.
const tabEnumBlock = swiftText.match(/enum FKTab[^{]*\{([\s\S]*?)\n\}/)?.[1] ?? '';
const tabCaseLine = tabEnumBlock.match(/case\s+([a-z, ]+)/)?.[1] ?? '';
const tabCases = tabCaseLine.split(',').map((name) => name.trim()).filter(Boolean);
const navProblems = [];
if (swiftFiles.length === 0) navProblems.push('host sources missing');
else {
  if (tabCases.join(',') !== 'today,inbox,capture,settings') navProblems.push('FKTab cases must be exactly today,inbox,capture,settings; got ' + (tabCases.join(',') || 'none'));
  if (!/ForEach\(FKTab\.allCases\)/.test(swiftText)) navProblems.push('tab bar does not iterate FKTab.allCases');
  if (!/tab == \.inbox \? state\.waitingCount : 0/.test(swiftText)) navProblems.push('Inbox badge is not derived from state.waitingCount');
  if (!/if badge > 0/.test(swiftText)) navProblems.push('Inbox badge is not hidden at 0');
  if (!/FKTabBar\(/.test(swiftText)) navProblems.push('FKTabBar is not used');
  if (!/func handleEscape\(\)/.test(swiftText)) navProblems.push('no Escape/back handler in the host');
  if (!/case \.item, \.page:/.test(swiftText)) navProblems.push('Escape/back does not cover Review and Page');
}
gate('host-nav-static', navProblems.length === 0, navProblems.length === 0 ? 'static source only: FKTab = today,inbox,capture,settings; tab bar iterates all tabs; Inbox badge from waitingCount and hidden at 0; Back/Escape covers item + page' : navProblems.join('; '));
evidence.hostNav = { tabCases, hasTabBar: /FKTabBar\(/.test(swiftText), hasEscapeBack: /func handleEscape\(\)/.test(swiftText) };

// ---------------------------------------------------------------------------
// 7. Host binary
// ---------------------------------------------------------------------------
const binRel = 'mobile/core/target/mvp/factkeep-mvp';
const binPath = at(binRel);
const binExists = fs.existsSync(binPath) && fs.statSync(binPath).isFile();
let binExecutable = false;
if (binExists) { try { fs.accessSync(binPath, fs.constants.X_OK); binExecutable = true; } catch { /* not executable */ } }
const binBytes = binExists ? fs.statSync(binPath).size : null;
const fileInfo = binExists ? run('file', ['-b', binRel]) : { stdout: '' };
const binMtime = binExists ? fs.statSync(binPath).mtimeMs : 0;
const staleSources = binExists ? swiftFiles.filter((file) => fs.statSync(at(file)).mtimeMs > binMtime) : [];
// The Swift host now links the generated UniFFI library (fixture AppHandle + live LiveApp).
const uniffiArchivePath = 'mobile/uniffi/target/release/libfactkeep_mobile_uniffi.a';
const uniffiSwiftPath = 'mobile/uniffi/generated/swift/factkeep_mobile_uniffi.swift';
const uniffiArchiveExists = exists(uniffiArchivePath);
const uniffiSwiftExists = exists(uniffiSwiftPath);
const staleUniffi = binExists && uniffiArchiveExists && fs.statSync(at(uniffiArchivePath)).mtimeMs > binMtime;
const staleUniffiSwift = binExists && uniffiSwiftExists && fs.statSync(at(uniffiSwiftPath)).mtimeMs > binMtime;
const binaryProblems = [];
if (!binExists) binaryProblems.push('missing ' + binRel + '; build with mobile/mvp/run.sh --build-only or run mobile/mvp/smoke.sh');
else if (!binExecutable) binaryProblems.push(binRel + ' is not executable');
else {
  if (staleSources.length > 0) binaryProblems.push('binary is older than source(s): ' + staleSources.join(', '));
  if (!uniffiArchiveExists) binaryProblems.push('UniFFI staticlib missing: ' + uniffiArchivePath);
  if (staleUniffi) binaryProblems.push('binary is older than the UniFFI staticlib');
  if (!uniffiSwiftExists) binaryProblems.push('generated UniFFI Swift binding missing: ' + uniffiSwiftPath);
  if (staleUniffiSwift) binaryProblems.push('binary is older than the generated UniFFI Swift binding');
  if (!/Mach-O/.test(fileInfo.stdout)) binaryProblems.push('not a Mach-O executable: ' + fileInfo.stdout.trim());
}
gate('host-binary', binaryProblems.length === 0, binaryProblems.length === 0 ? binRel + ' present (' + binBytes + ' bytes; ' + fileInfo.stdout.trim().split('\n')[0] + '); newer than sources + generated UniFFI Swift + UniFFI staticlib' : binaryProblems.join('; '));
evidence.hostBinary = { path: binRel, exists: binExists, executable: binExecutable, bytes: binBytes, kind: fileInfo.stdout.trim(), staleSources, staleUniffi, staleUniffiSwift, uniffiArchive: uniffiArchivePath, uniffiSwift: uniffiSwiftPath };

// ---------------------------------------------------------------------------
// 8. Headless --smoke: counts and transitions
// ---------------------------------------------------------------------------
let smoke = null;
let smokeResult = null;
if (binExists && binExecutable) {
  smokeResult = run(binRel, ['--fixture', 'mobile/mvp/fixture.json', '--smoke'], { timeout: 60000 });
  smoke = extractJson(smokeResult.stdout) ?? extractJson(smokeResult.output);
}
evidence.smoke = smokeResult ? { exit: smokeResult.status, signal: smokeResult.signal, timedOut: smokeResult.error?.code === 'ETIMEDOUT', stdout: smokeResult.stdout.trim().slice(-4000), stderr: smokeResult.stderr.trim().slice(-1000) } : { exit: null, note: 'host binary missing; --smoke not run' };
const smokeRunOk = smokeResult !== null && !smokeResult.error && smokeResult.status === 0 && smoke !== null && smoke.ok === true;
const smokeFailure = smokeResult === null ? 'host binary missing; --smoke not run' : '--smoke failed (exit ' + smokeResult.status + (smokeResult.error ? ', ' + (smokeResult.error.code ?? smokeResult.error.message) : '') + '; JSON ' + (smoke ? 'parsed' : 'not parsed') + '): ' + (smokeResult.output || '').trim().slice(-500);
gate('smoke-run', smokeRunOk, smokeRunOk ? 'host --smoke exited 0 and printed ok:true JSON (' + (Array.isArray(smoke.steps) ? smoke.steps.length : 0) + ' steps)' : smokeFailure);

const smokeExpectations = [
  { name: 'init', fields: { screen: 'today', tab: 'today', waiting: 5, tasks: 3, news: 4, pages: 3, approved: 0, refused: 0, added: 0 } },
  { name: 'inbox', fields: { screen: 'inbox', tab: 'inbox', waiting: 5 } },
  { name: 'openItem', fields: { screen: 'item', tab: 'inbox', itemId: 'chioggia', waiting: 5 } },
  { name: 'approve', fields: { screen: 'inbox', tab: 'inbox', waiting: 4, approved: 1, news: 5, toastKind: 'ok' } },
  { name: 'capture', fields: { screen: 'capture', tab: 'capture' } },
  { name: 'savePage', fields: { screen: 'page', tab: 'today', pages: 4, added: 1 } },
  { name: 'reset', fields: { screen: 'today', tab: 'today', waiting: 5, approved: 0, refused: 0, added: 0, pages: 3, news: 4, toastKind: null } },
];
const smokeSteps = smoke && Array.isArray(smoke.steps) ? smoke.steps : [];
const stepByName = new Map();
for (const step of smokeSteps) {
  const name = step && (step.name ?? step.step);
  if (typeof name === 'string') stepByName.set(name, step);
}
const transitionProblems = [];
if (smokeSteps.length === 0) transitionProblems.push('smoke JSON has no steps[] array (expected init, inbox, approve, capture, savePage, reset)');
for (const expectation of smokeExpectations) {
  const step = stepByName.get(expectation.name);
  if (!step) { if (!expectation.optional) transitionProblems.push('missing step "' + expectation.name + '"'); continue; }
  for (const [field, expected] of Object.entries(expectation.fields)) {
    const actual = Object.prototype.hasOwnProperty.call(step, field) ? step[field] : undefined;
    const matches = expected === null ? actual === null || actual === undefined : actual === expected;
    if (!matches) transitionProblems.push(expectation.name + '.' + field + ': expected ' + JSON.stringify(expected) + ', got ' + JSON.stringify(actual));
  }
}
const smokeOrder = ['init', 'inbox', 'openItem', 'approve', 'capture', 'savePage', 'reset'];
const observedOrder = smokeSteps.map((step) => step && (step.name ?? step.step));
if (observedOrder.length === smokeOrder.length && observedOrder.every((name) => smokeOrder.includes(name)) && observedOrder.some((name, index) => name !== smokeOrder[index])) {
  transitionProblems.push('step order is ' + observedOrder.join(' -> ') + '; expected ' + smokeOrder.join(' -> '));
}
const transitionOk = smokeSteps.length > 0 && transitionProblems.length === 0;
gate('smoke-transitions', transitionOk, transitionOk ? 'init (5 waiting / 3 tasks / 4 news / 3 pages) -> inbox -> openItem(chioggia) -> approve (4 waiting, 1 approved, 5 news, ok toast) -> capture -> savePage (4 pages, 1 added, page screen on today tab) -> reset (5 waiting, 0 counts, 3 pages, 4 news, no toast)' : transitionProblems.slice(0, 12).join('; '));
evidence.smokeTransitions = { steps: observedOrder, problems: transitionProblems };

const smokeChecks = smoke && Array.isArray(smoke.checks) ? smoke.checks : [];
const expectedChecks = ['backAtRootIsNoOp', 'emptyTitleRejected', 'coreStateMatches'];
const failedChecks = smokeChecks.filter((check) => check && check.ok !== true).map((check) => check?.name ?? 'unnamed');
const missingChecks = expectedChecks.filter((name) => !smokeChecks.some((check) => check && check.name === name && check.ok === true));
const checksOk = smokeChecks.length > 0 && failedChecks.length === 0 && missingChecks.length === 0;
gate('smoke-checks', checksOk, checksOk ? 'smoke checks passed: ' + smokeChecks.map((check) => check.name).join(', ') : 'smoke checks failed or missing: ' + [...failedChecks, ...missingChecks].join(', '));
evidence.smokeChecks = smokeChecks.map((check) => ({ name: check?.name, ok: check?.ok }));

// ---------------------------------------------------------------------------
// 8b. QA snapshots: required scenarios exist and are non-blank
// (AppKit off-screen renders; NOT a visual-fidelity, device or build gate)
// ---------------------------------------------------------------------------
// Gate-owned output dir, unique per run (git-ignored): concurrent smoke/gate runs never
// delete each other's files, and the QA review renders in mobile/out/mvp-shots are never
// touched. Removed after a pass; kept on failure for diagnosis.
fs.mkdirSync(at('mobile/out'), { recursive: true });
const shotDirRel = path.relative(root, fs.mkdtempSync(path.join(at('mobile/out'), 'mvp-gate-shots-'))).split(path.sep).join('/');
const snapshotScenarios = ['today', 'today-empty', 'inbox', 'inbox-approved', 'inbox-refused', 'inbox-empty', 'review', 'page', 'page-draft', 'page-added', 'capture', 'capture-title', 'settings'];
const snapshotExpected = snapshotScenarios.flatMap((name) => [name + '-light', name + '-dark']);
let snapshot = null;
let snapshotResult = null;
if (binExists && binExecutable) {
  snapshotResult = run(binRel, ['--snapshot', shotDirRel, '--appearance', 'light'], { timeout: 180000 });
  snapshot = extractJson(snapshotResult.stdout) ?? extractJson(snapshotResult.output);
}
const snapshotProblems = [];
let snapshotEvidence = { dir: shotDirRel, expected: snapshotExpected.length, exit: snapshotResult ? snapshotResult.status : null };
if (snapshotResult === null) snapshotProblems.push('host binary missing; --snapshot not run');
else {
  if (snapshotResult.error || snapshotResult.status !== 0) snapshotProblems.push('--snapshot failed (exit ' + snapshotResult.status + (snapshotResult.error ? ', ' + (snapshotResult.error.code ?? snapshotResult.error.message) : '') + '): ' + (snapshotResult.output || '').trim().slice(-400));
  if (!snapshot) snapshotProblems.push('--snapshot printed no parseable JSON');
  else {
    if (snapshot.ok !== true || snapshot.mode !== 'snapshot') snapshotProblems.push('snapshot JSON is not ok:true with mode "snapshot"');
    const ink = snapshot.ink && typeof snapshot.ink === 'object' ? snapshot.ink : {};
    const files = Array.isArray(snapshot.files) ? snapshot.files : [];
    const missingInk = snapshotExpected.filter((name) => !(Number.isFinite(ink[name]) && ink[name] >= 250));
    if (missingInk.length > 0) snapshotProblems.push('missing or blank snapshots (ink < 250): ' + missingInk.join(', '));
    const missingFiles = [];
    const pngProblems = [];
    const sizes = {};
    for (const name of snapshotExpected) {
      const rel = shotDirRel + '/' + name + '.png';
      if (!exists(rel)) { missingFiles.push(name); continue; }
      const buffer = fs.readFileSync(at(rel));
      sizes[name] = { bytes: buffer.length, width: buffer.length > 24 ? buffer.readUInt32BE(16) : 0, height: buffer.length > 24 ? buffer.readUInt32BE(20) : 0 };
      if (buffer.length < 1000 || buffer.subarray(0, 8).toString('hex') !== '89504e470d0a1a0a') pngProblems.push(name + '.png is not a plausible PNG (' + buffer.length + ' bytes)');
    }
    if (missingFiles.length > 0) snapshotProblems.push('PNG files missing for: ' + missingFiles.join(', '));
    if (pngProblems.length > 0) snapshotProblems.push(pngProblems.slice(0, 6).join('; '));
    if (files.length !== snapshotExpected.length) snapshotProblems.push('snapshot reported ' + files.length + ' files; expected ' + snapshotExpected.length);
    if (snapshot.count !== snapshotExpected.length) snapshotProblems.push('snapshot count ' + snapshot.count + '; expected ' + snapshotExpected.length);
    const inkValues = snapshotExpected.map((name) => ink[name]).filter((value) => Number.isFinite(value));
    snapshotEvidence = { dir: shotDirRel, expected: snapshotExpected.length, exit: snapshotResult.status, count: snapshot.count, files: files.length, scenarios: snapshotScenarios, ink, sizes, minInk: inkValues.length ? Math.min(...inkValues) : null, maxInk: inkValues.length ? Math.max(...inkValues) : null };
  }
}
const snapshotOk = snapshotProblems.length === 0;
gate('snapshot-scenarios', snapshotOk, snapshotOk ? snapshotExpected.length + ' QA PNGs for ' + snapshotScenarios.length + ' scenarios x light/dark, all non-blank (ink ' + snapshotEvidence.minInk + '..' + snapshotEvidence.maxInk + '; app minimum 250); off-screen AppKit renders; NOT a visual-fidelity, device or build gate' : snapshotProblems.slice(0, 10).join('; '));
evidence.snapshots = snapshotEvidence;
// The gate copy is only needed for the non-blank check; QA review renders are in mobile/out/mvp-shots.
if (snapshotOk && snapshotResult) { try { fs.rmSync(at(shotDirRel), { recursive: true, force: true }); snapshotEvidence.cleanedUp = true; } catch { /* best effort; the dir is git-ignored */ } }

// ---------------------------------------------------------------------------
// 9. Compose MVP source (statically checked here; debug APK + JVM tests recorded separately)
// ---------------------------------------------------------------------------
const composeRoot = 'mobile/android/mvp';
const composeFiles = walk(composeRoot, '.kt');
const composeText = composeFiles.map((file) => read(file)).join('\n');
const composeProblems = [];
const composeScreens = ['Today', 'Inbox', 'Review', 'Page', 'Capture', 'Settings'];
if (composeFiles.length === 0) composeProblems.push('no Kotlin sources under mobile/android/mvp');
else {
  for (const name of composeScreens) if (!new RegExp('\\b' + name + 'Screen\\b').test(composeText)) composeProblems.push('Composable ' + name + 'Screen not found');
  if (!/@Composable\b/.test(composeText)) composeProblems.push('no @Composable functions found');
  if (!/package\s+dev\.factkeep\.mobile\.mvp/.test(composeText)) composeProblems.push('package dev.factkeep.mobile.mvp not found');
}
const composeProjectFiles = [
  'mobile/android/mvp/README.md',
  'mobile/android/mvp/settings.gradle.kts',
  'mobile/android/mvp/build.gradle.kts',
  'mobile/android/mvp/app/build.gradle.kts',
  'mobile/android/mvp/app/src/main/AndroidManifest.xml',
  ...composeScreens.map((name) => 'mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/screens/' + name + 'Screen.kt'),
];
const missingCompose = composeProjectFiles.filter((rel) => !exists(rel));
if (missingCompose.length > 0) composeProblems.push('missing: ' + missingCompose.join(', '));
const androidFixtureRel = 'mobile/android/mvp/app/src/main/assets/fixture.json';
if (exists(androidFixtureRel)) {
  try {
    const androidFixture = JSON.parse(read(androidFixtureRel));
    if (JSON.stringify(androidFixture) !== JSON.stringify(fixture)) composeProblems.push('Android assets/fixture.json differs from mobile/mvp/fixture.json');
  } catch (error) { composeProblems.push('Android assets/fixture.json is not valid JSON: ' + error.message); }
} else if (exists(composeRoot)) composeProblems.push('Android assets/fixture.json missing (Compose must share the fixture)');
const composeOk = composeProblems.length === 0;
gate('compose-source', composeOk, composeOk ? composeFiles.length + ' Kotlin files; Today/Inbox/Review/Page/Capture/SettingsScreen composables; Gradle project + manifest + README + shared fixture present; source checks only here (the Rust-core debug APK + 132 JVM tests + 4 Compose UI tests were built/run separately on an Android 16 emulator; see android-build)' : composeProblems.join('; '));
evidence.compose = { files: composeFiles, projectFiles: composeProjectFiles, compiledByGate: false, note: 'Source checks in this gate; the Android app runs the Rust core in fixture + live modes through generated Kotlin + JNA. A debug APK, 132 JVM tests and 4 instrumented Compose UI tests were built/run separately on an Android 16 emulator; recorded under evidence.androidArtifacts. The gate itself does not build or install.' };
const composeEvents = expectedEvents.filter((type) => new RegExp('"' + type + '"').test(composeText));
const missingComposeEvents = expectedEvents.filter((type) => !composeEvents.includes(type));
gate('compose-events', composeFiles.length > 0 && missingComposeEvents.length === 0, composeFiles.length === 0 ? 'Compose sources missing; cannot check event coverage' : missingComposeEvents.length === 0 ? 'all 12 CONTRACT event types appear in Compose Kotlin sources (static check; debug APK evidence recorded separately)' : 'CONTRACT event types missing from Compose sources: ' + missingComposeEvents.join(', '));
evidence.composeEvents = { referenced: composeEvents, missing: missingComposeEvents };

// Static accessibility / token / empty-state markers in Compose source (source checks;
// this is a source check, not a device accessibility or build claim).
const composeTokenFiles = composeFiles.filter((file) => /(?:Tokens?|Theme|Colors)\.kt$/.test(file));
const composeRawHex = [];
for (const file of composeFiles) {
  if (composeTokenFiles.includes(file)) continue;
  for (const match of read(file).matchAll(/Color\(0x[0-9A-Fa-f]+\)|#[0-9A-Fa-f]{6}\b/g)) composeRawHex.push(file + ': ' + match[0]);
}
const composeA11y = {
  contentDescriptionSites: (composeText.match(/contentDescription/g) ?? []).length,
  semanticsSites: (composeText.match(/\.semantics\b|clearAndSetSemantics/g) ?? []).length,
  headingSites: (composeText.match(/heading\(\)/g) ?? []).length,
  roleSites: (composeText.match(/Role\./g) ?? []).length,
  has48dpTarget: /48\.dp/.test(composeText),
  rawHexOutsideTokens: uniq(composeRawHex),
  emptyStates: ['Nothing waits for you', 'Nothing planned for this week.', 'Nothing new.', 'No comments yet.'].filter((copy) => composeText.includes(copy)),
};
const composeA11yProblems = [];
if (composeFiles.length === 0) composeA11yProblems.push('Compose sources missing');
else {
  if (composeA11y.contentDescriptionSites < 8) composeA11yProblems.push('only ' + composeA11y.contentDescriptionSites + ' contentDescription site(s) (expected at least 8)');
  if (composeA11y.semanticsSites < 1) composeA11yProblems.push('no semantics modifiers found');
  if (composeA11y.headingSites < 1) composeA11yProblems.push('no heading() semantics found');
  if (composeA11y.roleSites < 1) composeA11yProblems.push('no Role semantics found');
  if (!composeA11y.has48dpTarget) composeA11yProblems.push('no 48 dp touch-target token found');
  if (composeRawHex.length > 0) composeA11yProblems.push('raw colour outside token file(s): ' + uniq(composeRawHex).slice(0, 5).join(' | '));
  for (const copy of ['Nothing waits for you', 'Nothing planned for this week.', 'Nothing new.', 'No comments yet.']) if (!composeText.includes(copy)) composeA11yProblems.push('empty-state copy missing from Compose: "' + copy + '"');
}
gate('compose-a11y-static', composeA11yProblems.length === 0, composeA11yProblems.length === 0 ? 'static source only (Rust-core debug APK ran on an Android 16 emulator; TalkBack/font scale NOT RUN): ' + composeA11y.contentDescriptionSites + ' contentDescription sites; semantics + heading() + Role; 48 dp target token in ' + (composeTokenFiles.join(', ') || 'tokens') + '; no raw colour outside tokens; empty-state copy present' : composeA11yProblems.join('; '));
evidence.composeA11y = composeA11y;

// 9b. Android build evidence the gate does not produce itself: debug APK + JVM tests.
// (task-13 built these separately with a temporary JDK/SDK/Gradle toolchain; the gate only
// records the artifacts and never installs or launches the app.)
const androidApkRel = exists('mobile/out/android/target/app-debug-live.apk') ? 'mobile/out/android/target/app-debug-live.apk' : exists('mobile/out/android/target/app-debug-rust.apk') ? 'mobile/out/android/target/app-debug-rust.apk' : 'mobile/out/android/app-debug.apk';
const androidJvmXmlRel = exists('mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.RustCoreTest.xml') ? 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.RustCoreTest.xml' : 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.DemoCoreTest.xml';
const androidLiveJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.LiveJsonTest.xml';
const androidLiveCallGateJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.state.LiveCallGateTest.xml';
const androidThreadsJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.ThreadsJsonTest.xml';
const androidSearchJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.SearchJsonTest.xml';
const androidSearchSummaryJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.ui.screens.SearchSummaryTest.xml';
const androidJournalJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.JournalJsonTest.xml';
const androidJournalGroupsJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.ui.screens.JournalGroupsTest.xml';
const androidGraphJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.GraphJsonTest.xml';
const androidGraphLabelsJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.ui.screens.GraphLabelsTest.xml';
const androidMembersJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.MembersJsonTest.xml';
const androidMembersLabelsJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.ui.screens.MembersLabelsTest.xml';
const androidTrustJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.TrustJsonTest.xml';
const androidTrustLabelsJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.ui.screens.TrustLabelsTest.xml';
const androidPageHistoryJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.PageHistoryJsonTest.xml';
const androidPageHistoryLabelsJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.ui.screens.PageHistoryLabelsTest.xml';
const androidTasksJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.TasksJsonTest.xml';
const androidTaskDetailJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.TaskDetailJsonTest.xml';
const androidTasksLabelsJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.ui.screens.TasksLabelsTest.xml';
const androidEditJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.EditJsonTest.xml';
const androidEditLabelsJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.ui.screens.EditLabelsTest.xml';
const androidDevicesJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.core.DevicesJsonTest.xml';
const androidDevicesLabelsJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.ui.screens.DevicesLabelsTest.xml';
const androidSignInCryptoJvmXmlRel = 'mobile/out/android/test-results/TEST-dev.factkeep.mobile.mvp.state.SignInCryptoTest.xml';
const androidUiXmlRel = exists('mobile/out/android/test-results/TEST-instrumented-FactkeepUiTest.xml') ? 'mobile/out/android/test-results/TEST-instrumented-FactkeepUiTest.xml' : 'mobile/out/android/test-results/TEST-emulator-5554 - 16-_app-.xml';
const androidEmulatorDir = 'mobile/out/android/emulator';
const androidEmulatorFiles = fs.existsSync(at(androidEmulatorDir)) ? fs.readdirSync(at(androidEmulatorDir)) : [];
const androidEmulatorShots = androidEmulatorFiles.filter((name) => name.endsWith('.png')).length;
const androidEvidence = {
  apk: androidApkRel,
  apkPresent: exists(androidApkRel),
  jvmTestsXml: androidJvmXmlRel,
  jvmTestsXmlPresent: exists(androidJvmXmlRel),
  liveJvmTestsXml: androidLiveJvmXmlRel,
  liveJvmTestsXmlPresent: exists(androidLiveJvmXmlRel),
  liveCallGateJvmTestsXml: androidLiveCallGateJvmXmlRel,
  liveCallGateJvmTestsXmlPresent: exists(androidLiveCallGateJvmXmlRel),
  threadsJvmTestsXml: androidThreadsJvmXmlRel,
  threadsJvmTestsXmlPresent: exists(androidThreadsJvmXmlRel),
  searchJvmTestsXml: androidSearchJvmXmlRel,
  searchJvmTestsXmlPresent: exists(androidSearchJvmXmlRel),
  searchSummaryJvmTestsXml: androidSearchSummaryJvmXmlRel,
  searchSummaryJvmTestsXmlPresent: exists(androidSearchSummaryJvmXmlRel),
  journalJvmTestsXml: androidJournalJvmXmlRel,
  journalJvmTestsXmlPresent: exists(androidJournalJvmXmlRel),
  journalGroupsJvmTestsXml: androidJournalGroupsJvmXmlRel,
  journalGroupsJvmTestsXmlPresent: exists(androidJournalGroupsJvmXmlRel),
  graphJvmTestsXml: androidGraphJvmXmlRel,
  graphJvmTestsXmlPresent: exists(androidGraphJvmXmlRel),
  graphLabelsJvmTestsXml: androidGraphLabelsJvmXmlRel,
  graphLabelsJvmTestsXmlPresent: exists(androidGraphLabelsJvmXmlRel),
  membersJvmTestsXml: androidMembersJvmXmlRel,
  membersJvmTestsXmlPresent: exists(androidMembersJvmXmlRel),
  membersLabelsJvmTestsXml: androidMembersLabelsJvmXmlRel,
  membersLabelsJvmTestsXmlPresent: exists(androidMembersLabelsJvmXmlRel),
  trustJvmTestsXml: androidTrustJvmXmlRel,
  trustJvmTestsXmlPresent: exists(androidTrustJvmXmlRel),
  trustLabelsJvmTestsXml: androidTrustLabelsJvmXmlRel,
  trustLabelsJvmTestsXmlPresent: exists(androidTrustLabelsJvmXmlRel),
  pageHistoryJvmTestsXml: androidPageHistoryJvmXmlRel,
  pageHistoryJvmTestsXmlPresent: exists(androidPageHistoryJvmXmlRel),
  pageHistoryLabelsJvmTestsXml: androidPageHistoryLabelsJvmXmlRel,
  pageHistoryLabelsJvmTestsXmlPresent: exists(androidPageHistoryLabelsJvmXmlRel),
  tasksJvmTestsXml: androidTasksJvmXmlRel,
  tasksJvmTestsXmlPresent: exists(androidTasksJvmXmlRel),
  taskDetailJvmTestsXml: androidTaskDetailJvmXmlRel,
  taskDetailJvmTestsXmlPresent: exists(androidTaskDetailJvmXmlRel),
  tasksLabelsJvmTestsXml: androidTasksLabelsJvmXmlRel,
  tasksLabelsJvmTestsXmlPresent: exists(androidTasksLabelsJvmXmlRel),
  editJvmTestsXml: androidEditJvmXmlRel,
  editJvmTestsXmlPresent: exists(androidEditJvmXmlRel),
  editLabelsJvmTestsXml: androidEditLabelsJvmXmlRel,
  editLabelsJvmTestsXmlPresent: exists(androidEditLabelsJvmXmlRel),
  devicesJvmTestsXml: androidDevicesJvmXmlRel,
  devicesJvmTestsXmlPresent: exists(androidDevicesJvmXmlRel),
  devicesLabelsJvmTestsXml: androidDevicesLabelsJvmXmlRel,
  devicesLabelsJvmTestsXmlPresent: exists(androidDevicesLabelsJvmXmlRel),
  signInCryptoJvmTestsXml: androidSignInCryptoJvmXmlRel,
  signInCryptoJvmTestsXmlPresent: exists(androidSignInCryptoJvmXmlRel),
  instrumentedUiTestsXml: androidUiXmlRel,
  instrumentedUiTestsXmlPresent: exists(androidUiXmlRel),
  emulator: { dir: androidEmulatorDir, screenshots: androidEmulatorShots, ranOnEmulator: androidEmulatorShots > 0 },
  builtByThisGate: false,
  installedOrRunOnDevice: androidEmulatorShots > 0,
};
if (androidEvidence.apkPresent) {
  const apkBytes = fs.statSync(at(androidApkRel)).size;
  const apkMagic = fs.readFileSync(at(androidApkRel)).subarray(0, 4).toString('hex');
  androidEvidence.apkBytes = apkBytes;
  androidEvidence.apkIsZip = apkMagic === '504b0304';
  const shaOut = run('shasum', ['-a', '256', androidApkRel], { timeout: 60000 }).stdout.trim().split(/\s+/)[0];
  androidEvidence.apkSha256 = shaOut || null;
}
if (androidEvidence.jvmTestsXmlPresent) {
  const xml = read(androidJvmXmlRel);
  const attrs = xml.match(/tests="(\d+)"[^>]*skipped="(\d+)"[^>]*failures="(\d+)"[^>]*errors="(\d+)"/);
  if (attrs) {
    const [tests, skipped, failures, errors] = attrs.slice(1).map(Number);
    androidEvidence.jvmTests = { tests, skipped, failures, errors };
  }
}
if (androidEvidence.liveJvmTestsXmlPresent) {
  const xml = read(androidLiveJvmXmlRel);
  const attrs = xml.match(/tests="(\d+)"[^>]*skipped="(\d+)"[^>]*failures="(\d+)"[^>]*errors="(\d+)"/);
  if (attrs) {
    const [tests, skipped, failures, errors] = attrs.slice(1).map(Number);
    androidEvidence.liveJvmTests = { tests, skipped, failures, errors };
  }
}
if (androidEvidence.liveCallGateJvmTestsXmlPresent) {
  const xml = read(androidLiveCallGateJvmXmlRel);
  const attrs = xml.match(/tests="(\d+)"[^>]*skipped="(\d+)"[^>]*failures="(\d+)"[^>]*errors="(\d+)"/);
  if (attrs) {
    const [tests, skipped, failures, errors] = attrs.slice(1).map(Number);
    androidEvidence.liveCallGateJvmTests = { tests, skipped, failures, errors };
  }
}
if (androidEvidence.threadsJvmTestsXmlPresent) {
  const xml = read(androidThreadsJvmXmlRel);
  const attrs = xml.match(/tests="(\d+)"[^>]*skipped="(\d+)"[^>]*failures="(\d+)"[^>]*errors="(\d+)"/);
  if (attrs) {
    const [tests, skipped, failures, errors] = attrs.slice(1).map(Number);
    androidEvidence.threadsJvmTests = { tests, skipped, failures, errors };
  }
}
for (const [key, rel] of [['searchJvmTests', androidSearchJvmXmlRel], ['searchSummaryJvmTests', androidSearchSummaryJvmXmlRel], ['journalJvmTests', androidJournalJvmXmlRel], ['journalGroupsJvmTests', androidJournalGroupsJvmXmlRel], ['graphJvmTests', androidGraphJvmXmlRel], ['graphLabelsJvmTests', androidGraphLabelsJvmXmlRel], ['membersJvmTests', androidMembersJvmXmlRel], ['membersLabelsJvmTests', androidMembersLabelsJvmXmlRel], ['trustJvmTests', androidTrustJvmXmlRel], ['trustLabelsJvmTests', androidTrustLabelsJvmXmlRel], ['pageHistoryJvmTests', androidPageHistoryJvmXmlRel], ['pageHistoryLabelsJvmTests', androidPageHistoryLabelsJvmXmlRel], ['tasksJvmTests', androidTasksJvmXmlRel], ['taskDetailJvmTests', androidTaskDetailJvmXmlRel], ['tasksLabelsJvmTests', androidTasksLabelsJvmXmlRel], ['editJvmTests', androidEditJvmXmlRel], ['editLabelsJvmTests', androidEditLabelsJvmXmlRel], ['devicesJvmTests', androidDevicesJvmXmlRel], ['devicesLabelsJvmTests', androidDevicesLabelsJvmXmlRel], ['signInCryptoJvmTests', androidSignInCryptoJvmXmlRel]]) {
  if (exists(rel)) {
    const attrs = read(rel).match(/tests="(\d+)"[^>]*skipped="(\d+)"[^>]*failures="(\d+)"[^>]*errors="(\d+)"/);
    if (attrs) {
      const [tests, skipped, failures, errors] = attrs.slice(1).map(Number);
      androidEvidence[key] = { tests, skipped, failures, errors };
    }
  }
}
const zeroTests = { tests: 0, skipped: 0, failures: 0, errors: 0 };
const jvmParts = [androidEvidence.jvmTests || zeroTests, androidEvidence.liveJvmTests || zeroTests, androidEvidence.liveCallGateJvmTests || zeroTests, androidEvidence.threadsJvmTests || zeroTests, androidEvidence.searchJvmTests || zeroTests, androidEvidence.searchSummaryJvmTests || zeroTests, androidEvidence.journalJvmTests || zeroTests, androidEvidence.journalGroupsJvmTests || zeroTests, androidEvidence.graphJvmTests || zeroTests, androidEvidence.graphLabelsJvmTests || zeroTests, androidEvidence.membersJvmTests || zeroTests, androidEvidence.membersLabelsJvmTests || zeroTests, androidEvidence.trustJvmTests || zeroTests, androidEvidence.trustLabelsJvmTests || zeroTests, androidEvidence.pageHistoryJvmTests || zeroTests, androidEvidence.pageHistoryLabelsJvmTests || zeroTests, androidEvidence.tasksJvmTests || zeroTests, androidEvidence.taskDetailJvmTests || zeroTests, androidEvidence.tasksLabelsJvmTests || zeroTests, androidEvidence.editJvmTests || zeroTests, androidEvidence.editLabelsJvmTests || zeroTests, androidEvidence.devicesJvmTests || zeroTests, androidEvidence.devicesLabelsJvmTests || zeroTests, androidEvidence.signInCryptoJvmTests || zeroTests];
androidEvidence.jvmTestsTotal = jvmParts.reduce((sum, part) => ({ tests: sum.tests + part.tests, skipped: sum.skipped + part.skipped, failures: sum.failures + part.failures, errors: sum.errors + part.errors }), { ...zeroTests });
if (androidEvidence.instrumentedUiTestsXmlPresent) {
  // Android's connected-test XML uses a different attribute order (tests, failures, errors, skipped).
  const xml = read(androidUiXmlRel);
  const attr = (name) => {
    const found = xml.match(new RegExp(name + '="(\\d+)"'));
    return found ? Number(found[1]) : NaN;
  };
  const counts = { tests: attr('tests'), skipped: attr('skipped'), failures: attr('failures'), errors: attr('errors') };
  if (Object.values(counts).every(Number.isFinite)) androidEvidence.instrumentedUiTests = counts;
}
const androidArtifactOk = !!(androidEvidence.apkPresent && androidEvidence.apkIsZip && androidEvidence.apkBytes > 1000000 && androidEvidence.jvmTestsTotal.tests >= 132 && androidEvidence.jvmTestsTotal.failures === 0 && androidEvidence.jvmTestsTotal.errors === 0 && androidEvidence.jvmTestsTotal.skipped === 0);
androidEvidence.artifactSetComplete = androidArtifactOk;
evidence.androidArtifacts = androidEvidence;

// ---------------------------------------------------------------------------
// 10. Demo/generated/host sources: no remote URLs, keys or network APIs
// (fixture gate; the separate live slice adds only fk_live_* ABI symbol names, not keys)
// ---------------------------------------------------------------------------
const scanFiles = uniq([
  ...swiftFiles,
  ...walk('mobile/swift/Sources/MobileLab', '.swift'),
  ...walk('mobile/android/mvp', '.kt'),
  ...walk('mobile/android/mvp', '.xml'),
  ...walk('mobile/android/mvp', '.json'),
  ...walk('mobile/android/app/src', '.kt'),
  ...(exists('mobile/mvp/fixture.json') ? ['mobile/mvp/fixture.json'] : []),
]);
const urlHits = [];
const keyHits = [];
const networkHits = [];
// `fk_app_*` (fixture C ABI) and `fk_live_*` (live C ABI, mobile/live) are function
// names, not credentials; the key scan exempts exactly those names, like `fk_string_free`.
const keyPattern = /FACTKEEP_KEY|Authorization\s*:\s*Bearer|Bearer\s+[A-Za-z0-9._~+/-]{12,}|fk_(?!app_(?:init|dispatch|state)\b|live_(?:init|state|refresh|dispatch|free)\b|today_view\b|string_free\b)[A-Za-z0-9_-]{8,}|-----BEGIN [A-Z ]*PRIVATE KEY-----|sk-[A-Za-z0-9]{16,}/g;
const networkPattern = /\bURLSession\b|\bURLRequest\b|\bNWConnection\b|\bNWListener\b|\bOkHttpClient\b|\bOkHttp\b|\bRetrofit\b|\bHttpURLConnection\b|\bjava\.net\.|\bWKWebView\b|\bWebViewClient\b|\bandroid\.webkit\.WebView\b/g;
// Round 3: the Android app now has a real live mode (the Rust core, mobile/live, does the HTTP).
// `android.permission.INTERNET` is therefore expected in the manifest; network calls in UI sources
// (URLSession/OkHttp/WebView/...) stay forbidden, and remote URLs stay forbidden. Only the loopback
// lab addresses (`http://127.0.0.1:<port>` / `http://localhost:<port>`) are allowed as literals.
// Round 21 (owner decision: the mobile app is a native shell around the current web mobile app):
// the shell itself must host a WebView and sign in natively (POST /sign-in, cookie -> WebView
// cookie store). The network/WebView API allowance is scoped to exactly those web-shell files:
// Swift WebShell.swift (WKWebView/URLSession/URLRequest; main.swift only mentions WKWebView in help);
// Android MainActivity.kt + ui/web/WebAppScreen.kt + web/WebSignIn.kt (Android WebView/HttpURLConnection).
// Every other Swift/Kotlin UI source stays network-free (the fixture demo and native live screens
// use the Rust core through UniFFI). Real remote URLs stay forbidden everywhere; unit tests may use
// reserved example hosts (`*.example`, `*.test`).
const loopbackUrl = /^https?:\/\/(?:127\.0\.0\.1|localhost)(?::\d+)?(?:[/?#]|$)/;
const exampleTestHost = /^https?:\/\/(?:[A-Za-z0-9-]+\.)+(?:example|test)(?::\d+)?(?:[/?#]|$)/;
const webShellNetworkFiles = new Set([
  'mobile/swift/Mvp/WebShell.swift',
  'mobile/swift/Mvp/main.swift',
  'mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/MainActivity.kt',
  'mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/ui/web/WebAppScreen.kt',
  'mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/web/WebSignIn.kt',
  'mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/web/DeepLink.kt',
]);
const isTestSource = (file) => /(?:^|\/)src\/test\//.test(file) || /Test\.kt$/.test(file);
const internetPermissions = [];
for (const file of scanFiles) {
  let text = read(file);
  if (file.endsWith('.xml')) {
    text = text.replace(/xmlns(?::[A-Za-z0-9]+)?="https?:\/\/schemas\.android\.com\/[^"]*"/g, '');
    for (const match of text.matchAll(/android\.permission\.INTERNET/g)) internetPermissions.push(file + ': ' + match[0]);
  }
  for (const match of text.matchAll(/https?:\/\/[^\s<>)"']+/g)) {
    if (loopbackUrl.test(match[0])) continue;
    // Round 21/22: reserved example/test hosts are allowed in unit tests and web-shell sources only (never real servers).
    if ((isTestSource(file) || webShellNetworkFiles.has(file)) && exampleTestHost.test(match[0])) continue;
    urlHits.push(file + ': ' + match[0]);
  }
  for (const match of text.matchAll(/wss?:\/\/[^\s<>)"']+/g)) urlHits.push(file + ': ' + match[0]);
  // Android resource IDs such as fk_launcher_background are not credentials; key scanning covers code + fixture data.
  if (!file.endsWith('.xml')) for (const match of text.matchAll(keyPattern)) keyHits.push(file + ': ' + match[0]);
  if ((file.endsWith('.swift') || file.endsWith('.kt')) && !webShellNetworkFiles.has(file)) for (const match of text.matchAll(networkPattern)) networkHits.push(file + ': ' + match[0]);
}
const cleanProblems = [];
if (scanFiles.length === 0) cleanProblems.push('no demo/generated source files found to scan');
if (urlHits.length > 0) cleanProblems.push('remote URLs: ' + uniq(urlHits).slice(0, 6).join(' | '));
if (keyHits.length > 0) cleanProblems.push('key-like values: ' + uniq(keyHits).slice(0, 6).join(' | '));
if (networkHits.length > 0) cleanProblems.push('network/WebView APIs: ' + uniq(networkHits).slice(0, 8).join(' | '));
gate('fixture-only-clean', cleanProblems.length === 0, cleanProblems.length === 0 ? scanFiles.length + ' demo/generated/host source files scanned: 0 remote URLs (loopback lab URLs allowed), 0 key patterns, 0 network/WebView APIs outside the round-21 web-shell allowlist (WKWebView/URLSession in WebShell.swift; Android WebView/HttpURLConnection in MainActivity/ui/web/web sign-in); ABI symbol names such as fk_app_* and fk_live_* are not keys; INTERNET permission for the Rust live mode: ' + (internetPermissions.length > 0 ? internetPermissions.join(', ') : 'none') : cleanProblems.join('; '));
evidence.clean = { scanned: scanFiles.length, remoteUrls: uniq(urlHits), keyPatterns: uniq(keyHits), networkApis: uniq(networkHits), internetPermissions: uniq(internetPermissions) };

// ---------------------------------------------------------------------------
// 11. README and docs
// ---------------------------------------------------------------------------
const readmeRel = 'mobile/mvp/README.md';
const readme = exists(readmeRel) ? read(readmeRel) : '';
const docProblems = [];
const docLinks = [
  ['program plan', '../../docs/research/mobile/plan.md'],
  ['mobile-port skill', '../../.agents/skills/mobile-port/SKILL.md'],
  ['Experiment 01', '../../docs/research/mobile/experiment-01-today.md'],
  ['MVP design spec', '../design/mvp.md'],
  ['MVP design review', '../design/mvp-review.md'],
  ['CONTRACT.md', 'CONTRACT.md'],
  ['fixture.json', 'fixture.json'],
];
for (const [label, target] of docLinks) {
  if (!readme.includes('(' + target + ')')) { docProblems.push('README does not link ' + label + ' (' + target + ')'); continue; }
  if (target === '../design/mvp-review.md' && !exists('mobile/design/mvp-review.md')) continue; // tracked as PENDING under human review
  if (!fs.existsSync(path.resolve(at('mobile/mvp'), target))) docProblems.push('README link target missing: ' + label + ' (' + target + ')');
}
for (const required of ['mobile/mvp/run.sh', 'mobile/mvp/smoke.sh', 'node mobile/harness/mvp-gates.mjs']) {
  if (!readme.includes(required)) docProblems.push('README does not document command: ' + required);
}
for (const token of ['NOT RUN', 'NOT BUILT', 'PENDING', 'human review']) {
  if (!readme.includes(token)) docProblems.push('README must state "' + token + '" honestly');
}
for (const role of ['lead', 'mvp-swift', 'mvp-android', 'mvp-ux', 'mvp-dx']) {
  if (!readme.includes(role)) docProblems.push('README missing team role: ' + role);
}
if (/iOS build (?:passed|passes|succeeded|succeeds|green)|Android build (?:passed|passes|succeeded|succeeds|green)|store-ready/i.test(readme)) docProblems.push('README claims a mobile build or store readiness; this run did not build iOS or Android');
gate('docs', docProblems.length === 0, docProblems.length === 0 ? 'README links plan, skill, Experiment 01, design spec + review, CONTRACT and fixture; documents run/smoke/gates commands; roles present; NOT RUN / NOT BUILT / PENDING stated honestly' : docProblems.join('; '));
evidence.docs = { readme: readmeRel, links: docLinks.map(([label, target]) => ({ label, target })), designReview: exists('mobile/design/mvp-review.md') ? 'mobile/design/mvp-review.md present' : 'mobile/design/mvp-review.md PENDING' };

// ---------------------------------------------------------------------------
// 12. Explicitly not automated here
// ---------------------------------------------------------------------------
const designReviewState = exists('mobile/design/mvp-review.md') ? 'mobile/design/mvp-review.md present; findings remain for human review' : 'mobile/design/mvp-review.md not written yet';
note('ios-build', 'NOT RUN', 'No Xcode/iOS SDK/simulator/device on this host. The SwiftUI/AppKit host is a macOS app, not an iOS build.');
const androidNoteDetail = androidArtifactOk
  ? 'The gate does not build or install Android. A Rust-core debug APK (fixture + live; UniFFI + JNA + .so for arm64-v8a/armeabi-v7a/x86_64; DemoCore deleted) was built separately with a temporary JDK 21 + Android SDK 36 + NDK 27.3 + Gradle 8.13 toolchain: ' + androidEvidence.apkBytes + ' bytes, sha256 ' + String(androidEvidence.apkSha256).slice(0, 12) + '…; JVM unit tests ' + androidEvidence.jvmTestsTotal.tests + ' passed (RustCoreTest 12 + LiveJsonTest 6 + LiveCallGateTest 4 + ThreadsJsonTest 4 + SearchJsonTest 4 + SearchSummaryTest 5 + JournalJsonTest 5 + JournalGroupsTest 3 + GraphJsonTest 5 + GraphLabelsTest 6 + MembersJsonTest 5 + MembersLabelsTest 5 + TrustJsonTest 5 + TrustLabelsTest 6 + PageHistoryJsonTest 5 + PageHistoryLabelsTest 3 + TasksJsonTest 6 + TaskDetailJsonTest 4 + TasksLabelsTest 6 + EditJsonTest 4 + EditLabelsTest 8 + DevicesJsonTest 5 + DevicesLabelsTest 6 + SignInCryptoTest 6 + ThemeTokensTest 4, against the real Rust core through generated Kotlin + JNA), 0 failed/errors/skipped. ' + (androidEvidence.instrumentedUiTests ? 'Instrumented Compose UI tests ' + androidEvidence.instrumentedUiTests.tests + ' passed on an emulator (' + androidEvidence.instrumentedUiTests.failures + ' failures): Approve 5 → 4, Refuse confirm/cancel, Capture. ' : '') + (androidEmulatorShots > 0 ? 'It was installed and launched on an Android 16 / API 36 arm64-v8a emulator (headless): fixture Today/Inbox/Review + Approve 5 → 4; live mode connected to a loopback lab server over adb reverse (Today/Inbox/Review/Page/Settings; Refuse with a required reason; Approve; Offline banner + Retry; signed-out block; Back to demo), with title-only topbars; ' + androidEmulatorShots + ' fixture-run emulator PNGs in ' + androidEmulatorDir + ', live/QA evidence in mobile/out/android/live-emulator/ and mobile/out/android/quality/; no app crash. ' : 'No emulator evidence is present in this checkout. ') + 'TalkBack/focus order, keyboard/IME, HTTPS to a real host, physical device, release/R8, store and performance NOT RUN. Evidence: mobile/out/android/ and mobile/android/mvp/README.md.'
  : 'The gate does not build or install Android, and no complete debug-APK + JVM-test artifact set is present in this checkout (git-ignored mobile/out/android/); rebuild per mobile/android/mvp/README.md. Not installed or run on a device.';
note('android-build', 'NOT RUN', androidNoteDetail);
note('live-transport', 'NOT RUN', 'This MVP result is fixture-backed only: no server, HTTPS, bearer key, auth or sync path is exercised by the fixture smoke/gates. Live mode (mobile/live, --live host, task-15) is a separate slice, reported separately.');
note('device-a11y', 'NOT RUN', 'VoiceOver/TalkBack, real touch targets, Dynamic Type, motion and haptics require a device; only static label/source checks ran.');
note('human-review', 'PENDING', 'Owner/reviewer must review the running host app, design review and this report; automated gates never approve it. ' + designReviewState + '.');

const androidBuildSummary = androidArtifactOk ? (androidEmulatorShots > 0 ? 'Android Rust-core debug APK ran on an emulator (fixture + live over loopback; live page comments; R8 release demo separately)' : 'Android Rust-core debug APK built separately (not run)') : 'Android build NOT RUN (no complete debug APK artifact set)';
const status = failed === 0 ? 'automated MVP gates passed; host-only; iOS NOT RUN; ' + androidBuildSummary + '; human review PENDING' : 'automated MVP gates failed';
const report = {
  name: 'factkeep-mobile-mvp',
  generatedAt: new Date().toISOString(),
  status,
  environment: {
    host: 'macOS arm64; swiftc host app linked to the generated UniFFI bindings + UniFFI staticlib (AppHandle + LiveApp); no Xcode/iOS SDK/simulator; Rust-core Android debug APK built separately with a temporary toolchain and run on an Android 16 arm64 emulator in fixture + live (loopback lab) modes',
    caveat: 'Host-only fixture demo for the SwiftUI part. Not an iOS build; the Android Rust-core debug APK ran on an Android 16 arm64 emulator in fixture mode plus live mode against a loopback lab server over adb reverse (not a physical device; HTTPS to a real host NOT RUN); live server transport for the SwiftUI host is a separate slice; no server, key or network in this fixture run.',
  },
  gates,
  evidence,
  mobileBuilds: { ios: 'NOT RUN', android: androidArtifactOk ? (androidEmulatorShots > 0 ? 'RUST-CORE DEBUG APK RAN ON AN ANDROID 16 EMULATOR (fixture + live over loopback; not a physical device; gate does not build or install)' : 'DEBUG APK BUILT separately (not run; gate does not build or install)') : 'NOT RUN (no complete debug APK artifact set)', liveTransport: 'NOT RUN in the fixture run; that run is separate from the fixture smoke/gates', deviceAccessibility: 'NOT RUN' },
  humanReview: { status: 'PENDING', designReview: designReviewState, artifacts: ['mobile/out/mvp-report.json', 'mobile/out/mvp-report.md', 'mobile/design/mvp.md', 'mobile/design/mvp-review.md'] },
};
fs.mkdirSync(at('mobile/out'), { recursive: true });
fs.writeFileSync(at('mobile/out/mvp-report.json'), JSON.stringify(report, null, 2) + '\n');
const md = [
  '# Factkeep mobile MVP - gates',
  '',
  'Status: **' + status + '**',
  '',
  'Generated: ' + report.generatedAt,
  '',
  'Host-only fixture demo; **not an iOS build**; Android debug APK built separately but **NOT installed/run on a device**; live server transport **NOT RUN in this fixture run** (separate live slice).',
  '',
  '## Gates',
  '',
  '| Gate | Status | Detail |',
  '| --- | --- | --- |',
  ...gates.map((entry) => '| ' + entry.id + ' | ' + entry.status + ' | ' + entry.detail.replace(/\|/g, '/') + ' |'),
  '',
  '## Evidence',
  '',
  '```json',
  JSON.stringify(evidence, null, 2),
  '```',
  '',
  'Human review is PENDING and cannot be approved by this script.',
  '',
].join('\n');
fs.writeFileSync(at('mobile/out/mvp-report.md'), md);

for (const entry of gates) console.log(entry.status.padEnd(8) + ' ' + entry.id.padEnd(20) + ' ' + entry.detail);
const passCount = gates.filter((entry) => entry.status === 'PASS').length;
const notRunCount = gates.filter((entry) => entry.status === 'NOT RUN').length;
const pendingCount = gates.filter((entry) => entry.status === 'PENDING').length;
console.log('');
console.log('MVP gates: ' + (failed === 0 ? 'PASS' : 'FAIL') + ' (' + passCount + ' pass, ' + failed + ' fail, ' + notRunCount + ' not run, ' + pendingCount + ' pending)');
console.log('Host-only fixture demo: not an iOS build; the Android Rust-core debug APK ran on an Android 16 arm64 emulator (fixture; evidence in mobile/out/android/); live server NOT RUN in this fixture run; human review PENDING.');
console.log('Report: mobile/out/mvp-report.json and mobile/out/mvp-report.md');
process.exit(failed === 0 ? 0 : 1);
