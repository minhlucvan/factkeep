#!/usr/bin/env node
// Standalone semantic-spec gate for the mobile MVP/live screen specs.
// It validates mobile/spec/screens/*.json against source anchors and QA evidence.
// It does NOT import mvp-gates.mjs and it never rebuilds the app or edits files.
//
// Exit codes: 0 = PASS, 1 = problems, 2 = NOT RUN (no evidence renders in this checkout).
// In a clean checkout the git-ignored mobile/out renders are absent: specs + anchors are
// still validated, but evidence is reported NOT RUN -- never a fake PASS.
//
//   node mobile/harness/spec-gates.mjs              specs + anchors + evidence
//   node mobile/harness/spec-gates.mjs --snapshots  also run check-snapshots.mjs (dHash baseline)
//   node mobile/harness/spec-gates.mjs --help
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const at = (rel) => path.join(root, rel);
const exists = (rel) => fs.existsSync(at(rel));
const read = (rel) => fs.readFileSync(at(rel), 'utf8');
const args = process.argv.slice(2);
if (args.includes('--help') || args.includes('-h')) {
  console.log('usage: node mobile/harness/spec-gates.mjs [--snapshots] [--help]');
  console.log('validates mobile/spec/screens/*.json against implementation anchors and mobile/out QA evidence.');
  process.exit(0);
}

const specDirRel = 'mobile/spec/screens';
const REQUIRED = {
  'inbox': ['inbox-data', 'inbox-empty', 'inbox-approved', 'inbox-refused'],
  'review': ['review-item', 'review-refuse-confirm'],
  'page': ['page-approved', 'page-draft', 'page-added'],
  'capture': ['capture-empty', 'capture-validation', 'capture-filled', 'capture-saved'],
  'settings': ['settings-fixture', 'settings-live'],
  'today-populated': ['today-data', 'today-empty'],
  'live': ['live-connect-form', 'live-today', 'live-review', 'live-page', 'live-page-edit', 'live-page-threads', 'live-page-history', 'live-tasks', 'live-task', 'live-search', 'live-journal', 'live-graph', 'live-members', 'live-trust', 'live-devices', 'live-refuse-reason', 'live-offline-banner', 'live-first-load-error', 'live-signed-out', 'live-settings'],
};
const KINDS = new Set(['implemented-behaviour', 'live-extension', 'web-referenced']);
const problems = [];
const warnings = [];
const counts = { specs: 0, states: 0, anchors: 0, anchorsVerified: 0, swiftAnchors: 0, androidAnchors: 0, evidenceListed: 0, evidencePresent: 0, evidenceMissing: 0 };
const stateIndex = new Map();
const evidenceSeen = new Set();
const missingEvidence = [];

function isText(value) { return typeof value === 'string' && value.trim().length > 0; }
function isObj(value) { return value !== null && typeof value === 'object' && !Array.isArray(value); }
function safeRel(value) { return isText(value) && !path.isAbsolute(value) && !value.includes('..') && !/\/Users\/|\/home\//.test(value); }

if (!fs.existsSync(at(specDirRel))) {
  console.log('FAIL specs-dir mobile/spec/screens is missing');
  process.exit(1);
}
const specFiles = fs.readdirSync(at(specDirRel)).filter((name) => name.endsWith('.json')).sort();
const specs = [];
for (const name of specFiles) {
  const rel = specDirRel + '/' + name;
  const base = name.replace(/\.json$/, '');
  let spec;
  try { spec = JSON.parse(read(rel)); } catch (error) { problems.push(rel + ': not valid JSON: ' + error.message); continue; }
  counts.specs += 1;
  if (spec.schema !== 1) problems.push(rel + ': schema must be 1');
  if (spec.spec !== base) problems.push(rel + ': spec must equal file base "' + base + '"');
  if (!isText(spec.title)) problems.push(rel + ': title is required');
  if (!KINDS.has(spec.kind)) problems.push(rel + ': kind must be one of ' + [...KINDS].join(', '));
  if (spec.kind !== 'web-referenced' && spec.reference?.web_reference !== null) problems.push(rel + ': web_reference must be null for ' + spec.kind + ' (no web parity claim)');
  if (spec.source_basis !== 'implemented') problems.push(rel + ': source_basis must be "implemented"');
  if (!safeRel(spec.design_contract) || !exists(spec.design_contract)) problems.push(rel + ': design_contract is missing: ' + spec.design_contract);
  if (!isObj(spec.reference) || !isText(spec.reference.note)) problems.push(rel + ': reference.note is required');
  if (!isObj(spec.reference) || !('web_reference' in spec.reference)) problems.push(rel + ': reference.web_reference is required (null for mobile-only/live)');
  if (isObj(spec.reference) && spec.reference.web_reference !== null && (!safeRel(spec.reference.web_reference) || !exists(spec.reference.web_reference))) problems.push(rel + ': reference.web_reference file is missing');
  if (isObj(spec.reference) && spec.reference.related_reference !== undefined && (!safeRel(spec.reference.related_reference) || !exists(spec.reference.related_reference))) problems.push(rel + ': reference.related_reference file is missing');
  if (!Array.isArray(spec.sources) || spec.sources.length === 0) problems.push(rel + ': sources[] is required');
  else for (const source of spec.sources) if (!safeRel(source) || !exists(source)) problems.push(rel + ': source file missing: ' + source);
  if (!Array.isArray(spec.states) || spec.states.length === 0) { problems.push(rel + ': states[] is required and must not be empty'); continue; }
  for (const state of spec.states) {
    counts.states += 1;
    const where = rel + '#' + (state?.id ?? '?');
    if (!isObj(state)) { problems.push(where + ': state must be an object'); continue; }
    if (!isText(state.id)) { problems.push(where + ': id is required'); continue; }
    if (stateIndex.has(state.id)) problems.push(where + ': duplicate state id (also ' + stateIndex.get(state.id) + ')');
    stateIndex.set(state.id, base);
    if (!isText(state.title)) problems.push(where + ': title is required');
    if (!isText(state.summary)) problems.push(where + ': summary is required');
    if (!isObj(state.data) || !isText(state.data.source) || !Array.isArray(state.data.fields) || state.data.fields.length === 0) problems.push(where + ': data.source and data.fields[] are required');
    if (!isObj(state.copy_ownership) || !Array.isArray(state.copy_ownership.core) || !Array.isArray(state.copy_ownership.view)) problems.push(where + ': copy_ownership.core[] and copy_ownership.view[] are required');
    if (!isObj(state.accessibility) || !Array.isArray(state.accessibility.labels) || state.accessibility.labels.length === 0 || !Array.isArray(state.accessibility.roles) || state.accessibility.roles.length === 0 || !isText(state.accessibility.targets)) problems.push(where + ': accessibility.labels[], roles[] and targets are required');
    if (!isText(state.theme)) problems.push(where + ': theme is required');
    if (!Array.isArray(state.known_gaps) || state.known_gaps.length === 0) problems.push(where + ': known_gaps[] is required (state "/none known" explicitly)');
    // Evidence: must point under mobile/out and exist (PNG must have a PNG signature; JSON must parse).
    if (!Array.isArray(state.evidence) || state.evidence.length === 0) problems.push(where + ': evidence[] is required');
    else for (const evidenceRel of state.evidence) {
      counts.evidenceListed += 1;
      if (!safeRel(evidenceRel) || !evidenceRel.startsWith('mobile/out/')) { problems.push(where + ': evidence must be a relative path under mobile/out/: ' + evidenceRel); continue; }
      evidenceSeen.add(evidenceRel);
      if (!exists(evidenceRel)) { counts.evidenceMissing += 1; missingEvidence.push(where + ' -> ' + evidenceRel); continue; }
      counts.evidencePresent += 1;
      if (evidenceRel.endsWith('.png')) {
        const buffer = fs.readFileSync(at(evidenceRel));
        if (buffer.length < 1000 || buffer.subarray(0, 8).toString('hex') !== '89504e470d0a1a0a') problems.push(where + ': evidence is not a plausible PNG: ' + evidenceRel);
      } else if (evidenceRel.endsWith('.json')) {
        try { JSON.parse(read(evidenceRel)); } catch (error) { problems.push(where + ': evidence JSON does not parse: ' + evidenceRel); }
      }
    }
    // Anchors: at least one Swift host anchor and one Android/Compose anchor per state.
    if (!Array.isArray(state.anchors) || state.anchors.length < 2) { problems.push(where + ': at least two anchors (Swift + Android) are required'); continue; }
    let swiftCount = 0;
    let androidCount = 0;
    for (const anchor of state.anchors) {
      counts.anchors += 1;
      if (!isObj(anchor) || !safeRel(anchor.file) || !isText(anchor.match) || anchor.match.trim().length < 4) { problems.push(where + ': anchor needs { file, match } with a non-trivial match'); continue; }
      if (anchor.file.startsWith('mobile/swift/Mvp/')) swiftCount += 1;
      if (anchor.file.startsWith('mobile/android/mvp/')) androidCount += 1;
      if (!exists(anchor.file)) { problems.push(where + ': anchor file missing: ' + anchor.file); continue; }
      if (!read(anchor.file).includes(anchor.match)) { problems.push(where + ': anchor match not found in ' + anchor.file + ': ' + JSON.stringify(anchor.match)); continue; }
      counts.anchorsVerified += 1;
      if (anchor.file.startsWith('mobile/swift/Mvp/')) counts.swiftAnchors += 1;
      if (anchor.file.startsWith('mobile/android/mvp/')) counts.androidAnchors += 1;
    }
    if (swiftCount === 0) problems.push(where + ': needs a Swift host anchor under mobile/swift/Mvp/');
    if (androidCount === 0) problems.push(where + ': needs an Android/Compose anchor under mobile/android/mvp/');
  }
  specs.push({ rel, base, spec });
}

// Required coverage from the round-4 task brief (states the specs must cover).
const coverageProblems = [];
for (const [base, requiredStates] of Object.entries(REQUIRED)) {
  const entry = specs.find((item) => item.base === base);
  if (!entry) { coverageProblems.push('missing spec file: ' + base + '.json'); continue; }
  const ids = new Set(entry.spec.states.map((state) => state.id));
  for (const id of requiredStates) if (!ids.has(id)) coverageProblems.push(base + ': missing required state ' + id);
}
for (const stateId of stateIndex.keys()) {
  const covered = Object.values(REQUIRED).some((ids) => ids.includes(stateId));
  if (!covered) warnings.push('state ' + stateId + ' is not in the required coverage list (extra state; allowed)');
}

// No home-folder paths / credentials in committed spec text.
for (const name of ['README.md', ...specFiles]) {
  const rel = specDirRel + '/' + name;
  if (!exists(rel)) continue;
  const text = read(rel);
  if (/\/Users\/|\/home\//.test(text)) problems.push(rel + ': contains a home-folder path');
  if (/FACTKEEP_KEY|Authorization\s*:\s*Bearer|-----BEGIN [A-Z ]*PRIVATE KEY-----/.test(text)) problems.push(rel + ': contains key-like material');
}

const evidenceState = counts.evidenceListed === 0 ? 'EMPTY' : counts.evidencePresent === 0 ? 'NOT RUN' : counts.evidenceMissing > 0 ? 'PARTIAL' : 'PASS';
const allProblems = [...problems, ...coverageProblems];
const pass = allProblems.length === 0 && evidenceState === 'PASS';
const notRun = allProblems.length === 0 && evidenceState === 'NOT RUN';

// Output
console.log('Spec gates - mobile MVP/live semantic specs');
console.log('specs dir: ' + specDirRel + '/ (' + counts.specs + ' spec file(s), ' + counts.states + ' state(s))');
for (const { spec } of specs) console.log('  ' + spec.spec.padEnd(18) + spec.states.length + ' state(s): ' + spec.states.map((state) => state.id).join(', '));
console.log('');
const rows = [];
const parseProblems = allProblems.filter((p) => p.startsWith('mobile/spec/') && !p.includes(': anchor'));
rows.push(['specs-parse', parseProblems.length === 0, parseProblems.length === 0 ? counts.specs + ' spec files parse; ' + counts.states + ' states; required schema fields present' : parseProblems.slice(0, 8).join('; ')]);
rows.push(['coverage', coverageProblems.length === 0, coverageProblems.length === 0 ? Object.keys(REQUIRED).length + ' required specs and ' + Object.values(REQUIRED).flat().length + ' required states covered' : coverageProblems.join('; ')]);
const anchorProblems = allProblems.filter((p) => p.includes('anchor'));
rows.push(['anchors', anchorProblems.length === 0, anchorProblems.length === 0 ? counts.anchorsVerified + '/' + counts.anchors + ' anchors matched in source (Swift ' + counts.swiftAnchors + ', Android ' + counts.androidAnchors + '); every state has a Swift + Android anchor' : anchorProblems.slice(0, 8).join('; ')]);
if (evidenceState === 'PASS') rows.push(['evidence', true, counts.evidencePresent + '/' + counts.evidenceListed + ' listed evidence files present (' + evidenceSeen.size + ' unique); PNG signatures and JSON parse checked']);
else if (evidenceState === 'NOT RUN') rows.push(['evidence', 'NOT RUN', '0/' + counts.evidenceListed + ' listed evidence files present in this checkout (git-ignored mobile/out/** is absent); specs+anchors validated, evidence NOT RUN']);
else rows.push(['evidence', false, counts.evidencePresent + '/' + counts.evidenceListed + ' evidence files present; missing: ' + missingEvidence.slice(0, 8).join('; ')]);
const otherProblems = allProblems.filter((p) => !parseProblems.includes(p) && !anchorProblems.includes(p));
rows.push(['consistency', otherProblems.length === 0, otherProblems.length === 0 ? 'state ids unique; evidence under mobile/out; design_contract/sources exist; no home paths or keys in specs' : otherProblems.join('; ')]);
for (const [id, ok, detail] of rows) console.log((ok === 'NOT RUN' ? 'NOT RUN ' : ok ? 'PASS    ' : 'FAIL    ') + id.padEnd(14) + detail);
for (const warning of warnings) console.log('WARN    ' + warning);
console.log('');
console.log('counts: screens/specs=' + counts.specs + ' states=' + counts.states + ' anchors=' + counts.anchorsVerified + '/' + counts.anchors + ' evidence=' + counts.evidencePresent + '/' + counts.evidenceListed + ' (' + evidenceSeen.size + ' unique)');

let exitCode = 0;
for (const problem of allProblems) console.log('PROBLEM ' + problem);
if (allProblems.length > 0 || evidenceState === 'PARTIAL' || evidenceState === 'EMPTY') { exitCode = 1; console.log('SPEC GATES: FAIL (' + allProblems.length + ' problem(s))'); }
else if (evidenceState === 'NOT RUN') { exitCode = 2; console.log('SPEC GATES: NOT RUN (specs + anchors pass; evidence renders absent in this checkout)'); }
else { exitCode = 0; console.log('SPEC GATES: PASS (' + counts.specs + ' specs, ' + counts.states + ' states, ' + counts.anchorsVerified + ' anchors, ' + evidenceSeen.size + ' evidence files)'); }

if (args.includes('--snapshots')) {
  const checker = 'mobile/harness/check-snapshots.mjs';
  if (!fs.existsSync(at(checker))) { console.log('SNAPSHOT GATE: FAIL (' + checker + ' is missing)'); process.exit(1); }
  console.log('');
  console.log('-- running ' + checker + ' --');
  const result = spawnSync(process.execPath, [checker, ...args.filter((arg) => arg !== '--snapshots')], { cwd: root, stdio: 'inherit' });
  const snapshotExit = result.status ?? 1;
  if (snapshotExit !== 0) process.exit(snapshotExit === 2 && exitCode === 0 ? 2 : 1);
  if (exitCode !== 0) process.exit(exitCode);
} else {
  process.exit(exitCode);
}
