#!/usr/bin/env node
// Perceptual-hash snapshot regression gate for the mobile MVP.
//
// - Swift fixture: fresh re-render of the 13 scenarios x light/dark with the fixture
//   binary into a temp dir (falls back to existing mobile/out/mvp-shots if the binary is
//   missing or the render fails), then compare dHash-64 against the committed baseline.
// - Android fixture quality evidence and live renders: RECORDED baselines only. The gate
//   never rebuilds Android or the live binary; it checks the evidence files when present
//   and reports NOT RUN when they are absent (clean checkout).
//
// Exit codes: 0 = PASS, 1 = FAIL (drift / blank / missing fresh render), 2 = NOT RUN.
// --record rewrites mobile/reference/native-baselines.json from current renders. It is the
// only way to re-baseline; if a fresh render drifts, report it before using --record.
//
//   node mobile/harness/check-snapshots.mjs [--tolerance N] [--record] [--help]
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import os from 'node:os';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const at = (rel) => path.join(root, rel);
const abs = (rel) => (path.isAbsolute(rel) ? rel : at(rel));
const exists = (rel) => fs.existsSync(at(rel));
const existsAny = (rel) => fs.existsSync(abs(rel));
const baselineRel = 'mobile/reference/native-baselines.json';
const binRel = 'mobile/core/target/mvp/factkeep-mvp';
const fixtureRel = 'mobile/mvp/fixture.json';
const qaShotsRel = 'mobile/out/mvp-shots';
const FIXTURE_SCENARIOS = ['today', 'today-empty', 'inbox', 'inbox-approved', 'inbox-refused', 'inbox-empty', 'review', 'page', 'page-draft', 'page-added', 'capture', 'capture-title', 'settings'];
const FIXTURE_KEYS = FIXTURE_SCENARIOS.flatMap((name) => [name + '-light', name + '-dark']);
const ANDROID_QUALITY = ['light-today', 'dark-today', 'dark-settings', 'dark-inbox', 'font200-today', 'font200-settings', 'landscape-settings', 'review-before-back'];
const ANDROID_LIVE = ['03-key-entered', '04-live-today', '05-live-review', '06-live-refuse-reason', '07-live-refuse-typed', '09-live-page-chioggia', '10-live-settings', '11-live-offline-banner', '13-live-signed-out'];
const args = process.argv.slice(2);
if (args.includes('--help') || args.includes('-h')) {
  console.log('usage: node mobile/harness/check-snapshots.mjs [--tolerance N] [--record]');
  console.log('compares dHash-64 of fresh Swift fixture renders (and recorded Android/live evidence) with');
  console.log(baselineRel + '; --record is an explicit reviewed re-baseline.');
  process.exit(0);
}
const recordMode = args.includes('--record');
const tolIndex = args.indexOf('--tolerance');
const toleranceArg = tolIndex >= 0 ? Number(args[tolIndex + 1]) : null;

// ---- PNG decode + dHash-64 (pure Node; no image dependency) --------------------
function decodePng(buffer) {
  if (buffer.subarray(0, 8).toString('hex') !== '89504e470d0a1a0a') throw new Error('not a PNG');
  let offset = 8; let width = 0; let height = 0; let bitDepth = 0; let colorType = 0; let interlace = 0;
  const idat = [];
  while (offset + 8 <= buffer.length) {
    const length = buffer.readUInt32BE(offset);
    const type = buffer.toString('ascii', offset + 4, offset + 8);
    const dataStart = offset + 8;
    const data = buffer.subarray(dataStart, dataStart + length);
    if (type === 'IHDR') { width = data.readUInt32BE(0); height = data.readUInt32BE(4); bitDepth = data[8]; colorType = data[9]; interlace = data[12]; }
    else if (type === 'IDAT') idat.push(data);
    else if (type === 'IEND') break;
    offset = dataStart + length + 4;
  }
  if (bitDepth !== 8 || (colorType !== 2 && colorType !== 6) || interlace !== 0) throw new Error('unsupported PNG (bitDepth ' + bitDepth + ', colorType ' + colorType + ', interlace ' + interlace + ')');
  const channels = colorType === 6 ? 4 : 3;
  const raw = zlib.inflateSync(Buffer.concat(idat));
  const stride = width * channels;
  const out = Buffer.alloc(width * height * channels);
  let pos = 0;
  for (let y = 0; y < height; y++) {
    const filter = raw[pos++];
    const rowStart = y * stride;
    const prevStart = (y - 1) * stride;
    for (let x = 0; x < stride; x++) {
      const value = raw[pos++];
      const a = x >= channels ? out[rowStart + x - channels] : 0;
      const b = y > 0 ? out[prevStart + x] : 0;
      const c = x >= channels && y > 0 ? out[prevStart + x - channels] : 0;
      let recon;
      if (filter === 0) recon = value;
      else if (filter === 1) recon = value + a;
      else if (filter === 2) recon = value + b;
      else if (filter === 3) recon = value + ((a + b) >> 1);
      else if (filter === 4) { const p = a + b - c; const pa = Math.abs(p - a); const pb = Math.abs(p - b); const pc = Math.abs(p - c); const pr = pa <= pb && pa <= pc ? a : pb <= pc ? b : c; recon = value + pr; }
      else throw new Error('bad PNG filter ' + filter);
      out[rowStart + x] = recon & 0xff;
    }
  }
  return { width, height, channels, pixels: out };
}

function analyze(buffer) {
  const img = decodePng(buffer);
  const { width, height, channels, pixels } = img;
  const lum = new Float64Array(width * height);
  for (let i = 0, p = 0; i < width * height; i++, p += channels) lum[i] = 0.299 * pixels[p] + 0.587 * pixels[p + 1] + 0.114 * pixels[p + 2];
  // Non-blank heuristic mirroring the host snapshot ink count (content band y 58..700 at 844).
  const scale = height / 844;
  const yStart = Math.min(height - 1, Math.floor(58 * scale));
  const yEnd = Math.min(height - 1, Math.floor(700 * scale));
  const bgIndex = (2 * width + 2) * channels;
  const bg = [pixels[bgIndex], pixels[bgIndex + 1], pixels[bgIndex + 2]];
  let ink = 0;
  for (let y = yStart; y < yEnd; y += 3) {
    for (let x = 2; x < width - 2; x += 3) {
      const p = (y * width + x) * channels;
      if (Math.abs(pixels[p] - bg[0]) + Math.abs(pixels[p + 1] - bg[1]) + Math.abs(pixels[p + 2] - bg[2]) > 45) ink += 1;
    }
  }
  // dHash-64: box-downscale luminance to 9x8, compare each row's 8 adjacent pairs.
  const cols = 9; const rows = 8;
  const avg = new Float64Array(cols * rows);
  for (let ty = 0; ty < rows; ty++) {
    const y0 = Math.floor((ty * height) / rows);
    const y1 = Math.max(y0 + 1, Math.floor(((ty + 1) * height) / rows));
    for (let tx = 0; tx < cols; tx++) {
      const x0 = Math.floor((tx * width) / cols);
      const x1 = Math.max(x0 + 1, Math.floor(((tx + 1) * width) / cols));
      let sum = 0; let count = 0;
      for (let y = y0; y < y1; y++) for (let x = x0; x < x1; x++) { sum += lum[y * width + x]; count += 1; }
      avg[ty * cols + tx] = sum / Math.max(1, count);
    }
  }
  let hash = 0n;
  for (let ty = 0; ty < rows; ty++) for (let tx = 0; tx < cols - 1; tx++) hash = (hash << 1n) | (avg[ty * cols + tx] > avg[ty * cols + tx + 1] ? 1n : 0n);
  return { width, height, ink, hash: hash.toString(16).padStart(16, '0') };
}

function hamming(a, b) {
  let x = BigInt('0x' + a) ^ BigInt('0x' + b);
  let distance = 0;
  while (x > 0n) { distance += Number(x & 1n); x >>= 1n; }
  return distance;
}

function hashFile(rel) {
  return analyze(fs.readFileSync(abs(rel)));
}

function renderFresh() {
  if (!exists(binRel)) return { ok: false, reason: 'fixture binary missing: ' + binRel, files: null, tmp: null };
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'fk-snap-check-'));
  const result = spawnSync(binRel, ['--fixture', fixtureRel, '--snapshot', tmp, '--appearance', 'light'], { cwd: root, encoding: 'utf8', timeout: 180000 });
  const output = ((result.stdout ?? '') + (result.stderr ?? '')).trim();
  if (result.error || result.status !== 0) return { ok: false, reason: 'fresh render failed (exit ' + result.status + (result.error ? ', ' + result.error.code : '') + '): ' + output.slice(-300), files: null, tmp };
  const written = fs.readdirSync(tmp).filter((name) => name.endsWith('.png'));
  const missing = FIXTURE_KEYS.filter((name) => !written.includes(name + '.png'));
  if (missing.length > 0) return { ok: false, reason: 'fresh render exited 0 but wrote ' + written.length + '/26 PNGs (missing ' + missing.slice(0, 4).join(', ') + '); output: ' + output.slice(-200), files: null, tmp };
  return { ok: true, reason: 'fresh render from ' + binRel, files: tmp, tmp };
}

function groupEntries(group, spec) {
  const entries = {};
  for (const name of spec) {
    const file = name + '.png';
    const rel = group.evidenceDir + '/' + file;
    if (!exists(rel)) return { entries, missing: spec.filter((n) => !exists(group.evidenceDir + '/' + n + '.png')) };
  }
  for (const name of spec) {
    const rel = group.evidenceDir + '/' + name + '.png';
    const info = hashFile(rel);
    entries[name] = { file: name + '.png', hash: info.hash, width: info.width, height: info.height, ink: info.ink };
  }
  return { entries, missing: [] };
}

// ---- record mode ----------------------------------------------------------------
if (recordMode) {
  const fresh = renderFresh();
  let swiftDir = qaShotsRel; let swiftSource = 'existing QA renders ' + qaShotsRel; let swiftTemp = null;
  if (fresh.ok) { swiftDir = fresh.files; swiftSource = fresh.reason; swiftTemp = fresh.tmp; }
  else if (!exists(qaShotsRel)) { console.log('SNAPSHOT BASELINE: FAIL (cannot record Swift fixture: ' + fresh.reason + '; and ' + qaShotsRel + ' is absent)'); process.exit(1); }
  else console.log('NOTE: ' + fresh.reason + '; recording from existing ' + qaShotsRel + ' instead of a fresh render');
  const swiftEntries = {};
  const missingSwift = [];
  for (const name of FIXTURE_KEYS) {
    const rel = swiftDir + '/' + name + '.png';
    if (!existsAny(rel)) { missingSwift.push(name); continue; }
    const info = hashFile(rel);
    swiftEntries[name] = { file: name + '.png', hash: info.hash, width: info.width, height: info.height, ink: info.ink };
  }
  const toGroup = (dir, spec) => {
    const entries = {}; const missing = [];
    for (const name of spec) {
      const rel = dir + '/' + name + '.png';
      if (!exists(rel)) { missing.push(name); continue; }
      const info = hashFile(rel);
      entries[name] = { file: name + '.png', hash: info.hash, width: info.width, height: info.height, ink: info.ink };
    }
    return { entries, missing };
  };
  const quality = toGroup('mobile/out/android/quality', ANDROID_QUALITY);
  const androidLive = toGroup('mobile/out/android/live-emulator', ANDROID_LIVE);
  const liveDir = 'mobile/out/mvp-live-shots';
  const liveNames = exists(liveDir) ? fs.readdirSync(at(liveDir)).filter((name) => name.endsWith('.png')).map((name) => name.replace(/\.png$/, '')).sort() : [];
  const liveHost = toGroup(liveDir, liveNames);
  const baseline = {
    schema: 1,
    algorithm: 'dhash-64',
    description: '64-bit difference hash: luminance box-downscaled to 9x8, each row compared on 8 adjacent pairs (64 bits, hex). Hamming distance is the number of differing bits.',
    tolerance: 8,
    recordedAt: new Date().toISOString(),
    recording_note: 'Recorded once from current renders. Swift fixture: ' + swiftSource + '. Android fixture quality, Android live-emulator and live-host entries are recorded evidence baselines only (no re-render). If a later fresh render drifts, report it; do not silently re-record.',
    groups: {
      'swift-fixture': { kind: 'fresh-render', re_render: true, evidenceDir: qaShotsRel, command: 'mobile/core/target/mvp/factkeep-mvp --fixture mobile/mvp/fixture.json --snapshot <tmpdir> --appearance light', entries: swiftEntries },
      'android-fixture-quality': { kind: 'recorded', re_render: false, evidenceDir: 'mobile/out/android/quality', entries: quality.entries },
      'android-live-emulator': { kind: 'recorded', re_render: false, evidenceDir: 'mobile/out/android/live-emulator', entries: androidLive.entries },
      'live-host': { kind: 'recorded', re_render: false, evidenceDir: liveDir, entries: liveHost.entries },
    },
  };
  fs.mkdirSync(at('mobile/reference'), { recursive: true });
  fs.writeFileSync(at(baselineRel), JSON.stringify(baseline, null, 2) + '\n');
  if (swiftTemp) { try { fs.rmSync(swiftTemp, { recursive: true, force: true }); } catch { /* temp */ } }
  const missingAll = [...missingSwift.map((n) => 'swift-fixture/' + n), ...quality.missing.map((n) => 'android-fixture-quality/' + n), ...androidLive.missing.map((n) => 'android-live-emulator/' + n), ...liveHost.missing.map((n) => 'live-host/' + n)];
  console.log('SNAPSHOT BASELINE: recorded ' + Object.keys(swiftEntries).length + ' swift-fixture, ' + Object.keys(quality.entries).length + ' android-fixture-quality, ' + Object.keys(androidLive.entries).length + ' android-live-emulator, ' + Object.keys(liveHost.entries).length + ' live-host hashes -> ' + baselineRel);
  if (missingAll.length > 0) { console.log('NOTE: entries not available to record: ' + missingAll.join(', ')); }
  const blankSwift = Object.entries(swiftEntries).filter(([, entry]) => entry.ink < 250).map(([name]) => name);
  if (blankSwift.length > 0) { console.log('SNAPSHOT BASELINE: FAIL (blank Swift renders: ' + blankSwift.join(', ') + ')'); process.exit(1); }
  process.exit(0);
}

// ---- check mode -----------------------------------------------------------------
if (!exists(baselineRel)) { console.log('SNAPSHOT GATE: FAIL (baseline missing: ' + baselineRel + '; run with --record once)'); process.exit(1); }
let baseline;
try { baseline = JSON.parse(fs.readFileSync(at(baselineRel), 'utf8')); } catch (error) { console.log('SNAPSHOT GATE: FAIL (baseline is not valid JSON: ' + error.message + ')'); process.exit(1); }
const tolerance = Number.isFinite(toleranceArg) ? toleranceArg : (Number.isFinite(baseline.tolerance) ? baseline.tolerance : 8);
const problems = [];
let notRun = 0;
let checked = 0;
let minDistance = null; let maxDistance = null; let sumDistance = 0; const allDistances = [];
console.log('Snapshot baseline gate - dHash-64, Hamming tolerance ' + tolerance);
console.log('baseline: ' + baselineRel + ' (recorded ' + baseline.recordedAt + ')');

// Swift fixture group: fresh render, or reuse existing QA renders when the binary is missing/fails.
const swiftGroup = baseline.groups?.['swift-fixture'];
let fresh = { ok: false, reason: 'no render attempted', files: null, tmp: null };
if (swiftGroup) {
  console.log('');
  console.log('== swift-fixture (fresh render; baseline ' + Object.keys(swiftGroup.entries ?? {}).length + ' entries) ==');
  fresh = renderFresh();
  let dir = null; let sourceNote = '';
  if (fresh.ok) { dir = fresh.files; sourceNote = 'fresh render (' + fresh.reason + ')'; }
  else if (exists(qaShotsRel)) { dir = qaShotsRel; sourceNote = 'REUSED existing renders (' + fresh.reason + ')'; console.log('NOTE: ' + fresh.reason + '; reusing existing ' + qaShotsRel + ' (not a fresh check of the current binary)'); }
  else { console.log('NOT RUN swift-fixture: ' + fresh.reason + ' and ' + qaShotsRel + ' is absent'); notRun += 1; }
  if (dir) {
    console.log('source: ' + sourceNote);
    const qaDir = exists(qaShotsRel) ? qaShotsRel : null; let qaCompared = 0; let qaDrift = 0; let qaMax = 0; const qaDriftNames = [];
    for (const [name, entry] of Object.entries(swiftGroup.entries ?? {})) {
      const rel = dir + '/' + name + '.png';
      if (!existsAny(rel)) { problems.push('swift-fixture/' + name + ': missing render ' + name + '.png'); console.log('FAIL    swift-fixture/' + name + ' missing ' + name + '.png'); continue; }
      let info;
      try { info = hashFile(rel); } catch (error) { problems.push('swift-fixture/' + name + ': cannot decode PNG: ' + error.message); console.log('FAIL    swift-fixture/' + name + ' decode error: ' + error.message); continue; }
      const distance = hamming(info.hash, entry.hash);
      checked += 1; allDistances.push(distance); sumDistance += distance;
      if (minDistance === null || distance < minDistance) minDistance = distance;
      if (maxDistance === null || distance > maxDistance) maxDistance = distance;
      const blank = info.ink < 250;
      const drifted = distance > tolerance;
      if (blank) problems.push('swift-fixture/' + name + ': blank render (ink ' + info.ink + ' < 250)');
      if (drifted) problems.push('swift-fixture/' + name + ': hamming ' + distance + ' > tolerance ' + tolerance + ' (baseline ' + entry.hash + ', current ' + info.hash + ')');
      console.log((blank || drifted ? 'FAIL    ' : 'PASS    ') + 'swift-fixture/' + name.padEnd(22) + ' hamming=' + String(distance).padStart(2) + '  ink=' + String(info.ink).padStart(6) + '  ' + info.width + 'x' + info.height);
      // Also report whether the current binary still matches the committed QA renders.
      if (qaDir && fresh.ok) {
        const qaRel = qaDir + '/' + name + '.png';
        if (exists(qaRel)) { qaCompared += 1; try { const qaInfo = hashFile(qaRel); const qaDist = hamming(info.hash, qaInfo.hash); if (qaDist > 0) { qaDrift += 1; if (qaDist > qaMax) qaMax = qaDist; qaDriftNames.push(name + ' (hamming ' + qaDist + ')'); } } catch { /* ignore */ } }
      }
    }
    if (qaCompared > 0) console.log('QA-vs-fresh note: ' + (qaDrift === 0 ? 'all ' + qaCompared + ' existing QA renders match the fresh render hash' : qaDrift + '/' + qaCompared + ' existing QA renders differ from fresh render (max hamming ' + qaMax + '; ' + qaDriftNames.join(', ') + ') - report as evidence drift, not silently rebased'));
  }
} else { problems.push('baseline has no swift-fixture group'); }

// Recorded groups: compare present evidence files with recorded hashes; absent evidence = NOT RUN.
for (const [groupId, group] of Object.entries(baseline.groups ?? {})) {
  if (groupId === 'swift-fixture') continue;
  const entries = Object.entries(group.entries ?? {});
  console.log('');
  console.log('== ' + groupId + ' (recorded baseline, ' + (group.re_render ? 're-render' : 'no re-render') + ', ' + entries.length + ' entries) ==');
  let groupChecked = 0; let groupMissing = 0; let groupFail = 0; let groupMin = null; let groupMax = null;
  for (const [name, entry] of entries) {
    const rel = group.evidenceDir + '/' + name + '.png';
    if (!exists(rel)) { groupMissing += 1; continue; }
    let info;
    try { info = hashFile(rel); } catch (error) { groupFail += 1; problems.push(groupId + '/' + name + ': cannot decode PNG: ' + error.message); console.log('FAIL    ' + groupId + '/' + name + ' decode error: ' + error.message); continue; }
    const distance = hamming(info.hash, entry.hash);
    groupChecked += 1; checked += 1;
    if (groupMin === null || distance < groupMin) groupMin = distance;
    if (groupMax === null || distance > groupMax) groupMax = distance;
    const drifted = distance > tolerance;
    if (drifted) { groupFail += 1; problems.push(groupId + '/' + name + ': hamming ' + distance + ' > tolerance ' + tolerance + ' (baseline ' + entry.hash + ', current ' + info.hash + ')'); }
    console.log((drifted ? 'FAIL    ' : 'PASS    ') + (groupId + '/' + name).padEnd(42) + ' hamming=' + String(distance).padStart(2) + '  ink=' + String(info.ink).padStart(6) + '  ' + info.width + 'x' + info.height);
  }
  if (groupMissing > 0) { notRun += groupMissing; console.log('NOT RUN ' + groupId + ': ' + groupMissing + '/' + entries.length + ' evidence file(s) absent in this checkout (recorded baseline only; no re-render)'); }
  if (groupChecked > 0) console.log('summary ' + groupId + ': ' + groupChecked + ' checked, ' + groupFail + ' drifted, ' + groupMissing + ' absent; hamming min=' + groupMin + ' max=' + groupMax);
}

if (fresh.tmp) { try { fs.rmSync(fresh.tmp, { recursive: true, force: true }); } catch { /* temp */ } }

const meanDistance = allDistances.length > 0 ? (sumDistance / allDistances.length) : null;
console.log('');
console.log('Swift fresh-render distances: min=' + (minDistance ?? 'n/a') + ' max=' + (maxDistance ?? 'n/a') + ' mean=' + (meanDistance === null ? 'n/a' : meanDistance.toFixed(2)) + ' over ' + allDistances.length + ' scenario(s); tolerance ' + tolerance);
console.log('checked entries=' + checked + ' notRun entries=' + notRun + ' problems=' + problems.length);
for (const problem of problems) console.log('PROBLEM ' + problem);
if (problems.length > 0) { console.log('SNAPSHOT GATE: FAIL (' + problems.length + ' problem(s))'); process.exit(1); }
if (notRun > 0) { console.log('SNAPSHOT GATE: NOT RUN (' + notRun + ' evidence entry/entries unavailable; nothing drifted where checked)'); process.exit(2); }
console.log('SNAPSHOT GATE: PASS (' + checked + ' entries within tolerance ' + tolerance + '; baseline ' + baselineRel + ')');
process.exit(0);
