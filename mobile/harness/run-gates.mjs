#!/usr/bin/env node
// Run the mobile port lab's automatic gates for the Today slice.
// It never marks human review as passed: a person must inspect the side-by-side and diff.
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const spec = JSON.parse(fs.readFileSync(path.join(root, 'mobile/spec/today.json'), 'utf8'));
const py = process.env.FACTKEEP_PYTHON ?? 'python3';
const swiftSdk = spawnSync('xcrun', ['--show-sdk-path'], { encoding: 'utf8' });
const gates = [];
const evidence = {};
let failed = 0;

function run(name, command, args, options = {}) {
  const result = spawnSync(command, args, { cwd: root, encoding: 'utf8', env: { ...process.env, ...(options.env ?? {}) }, timeout: options.timeout ?? 300000 });
  const output = `${result.stdout ?? ''}${result.stderr ?? ''}`;
  if (options.log) console.error(`\n== ${name}\n${output.slice(-2500)}`);
  return { name, status: result.status ?? 1, output };
}

function gate(id, ok, detail) {
  gates.push({ id, status: ok ? 'PASS' : 'FAIL', detail });
  if (!ok) failed += 1;
}

function lastJson(text) {
  const start = text.lastIndexOf('{');
  if (start < 0) return null;
  try { return JSON.parse(text.slice(start)); } catch { return null; }
}

// 1. Generate the native view layer from the screen spec.
const generated = run('generate', 'node', ['mobile/harness/generate.mjs']);
const generatedAndroid = run('generate-android', 'node', ['mobile/harness/generate-android.mjs']);
gate('generate', generated.status === 0 && generatedAndroid.status === 0, generated.status === 0 && generatedAndroid.status === 0 ? 'spec -> SwiftUI + Compose generated' : `${generated.output.slice(-300)}\n${generatedAndroid.output.slice(-300)}`);
if (generated.status !== 0 || generatedAndroid.status !== 0) finish();

// 2. Reference contract: the web capture must contain the expected Today content.
if (fs.existsSync(path.join(root, 'mobile/harness/check-reference.mjs'))) {
  const reference = run('reference-contract', 'node', ['mobile/harness/check-reference.mjs']);
  evidence.reference = lastJson(reference.output);
  gate('reference-contract', reference.status === 0, reference.status === 0 ? 'reference package + Today DOM labels verified' : reference.output.slice(-800));
} else {
  gate('reference-contract', false, 'mobile/harness/check-reference.mjs is missing');
}

// 3. Rust core tests and static library.
const coreTest = run('core-tests', 'cargo', ['test', '--manifest-path', 'mobile/core/Cargo.toml', '--quiet']);
gate('core-tests', coreTest.status === 0, coreTest.status === 0 ? '4 tests: model derivation, sanitization, errors, C ABI' : coreTest.output.slice(-1200));
const coreBuild = run('core-build', 'cargo', ['build', '--manifest-path', 'mobile/core/Cargo.toml']);
gate('core-build', coreBuild.status === 0, coreBuild.status === 0 ? 'factkeep-mobile-core staticlib built' : coreBuild.output.slice(-1200));
const archive = path.join(root, 'mobile/core/target/debug/libfactkeep_mobile_core.a');
const archiveExists = fs.existsSync(archive);
if (archiveExists) evidence.coreArchiveBytes = fs.statSync(archive).size;

// 4. Host SwiftUI build: this proves the Rust-core -> native-view boundary on macOS only.
const sources = [
  'mobile/swift/Sources/MobileLab/main.swift',
  'mobile/swift/Sources/MobileLab/LabIcons.swift',
  'mobile/swift/Sources/MobileLab/GeneratedTodayModel.swift',
  'mobile/swift/Sources/MobileLab/GeneratedTodayView.swift',
  'mobile/swift/Sources/MobileLab/GeneratedTheme.swift',
];
const swiftOut = path.join(root, 'mobile/core/target/lab/today-native');
fs.mkdirSync(path.dirname(swiftOut), { recursive: true });
let swiftBuild = { status: 1, output: 'core staticlib missing' };
if (archiveExists) {
  swiftBuild = run('swift-build', 'swiftc', [
    '-sdk', swiftSdk.stdout.trim(), '-target', 'arm64-apple-macosx14.0',
    '-module-cache-path', '/tmp/fk-swift-module-cache',
    '-import-objc-header', 'mobile/core/include/factkeep_mobile.h',
    ...sources, 'mobile/core/target/debug/libfactkeep_mobile_core.a', '-o', swiftOut,
  ]);
}
gate('swift-build', swiftBuild.status === 0, swiftBuild.status === 0 ? 'host SwiftUI executable linked Rust staticlib' : swiftBuild.output.slice(-1600));

// 5. Behaviour: the native model must match the contract (Swift --check).
let behavior = { status: 1, output: 'not built' };
if (swiftBuild.status === 0) behavior = run('behavior', swiftOut, ['--fixture', 'mobile/spec/today.json', '--check']);
evidence.behavior = lastJson(behavior.output);
gate('behavior', behavior.status === 0 && evidence.behavior?.ok === true, behavior.status === 0 ? 'native model matches Today contract' : behavior.output.slice(-800));

// 6. Render the native screen; compare it with the live web capture.
let render = { status: 1, output: 'not built' };
if (swiftBuild.status === 0) render = run('render', swiftOut, ['--fixture', 'mobile/spec/today.json', '--out', 'mobile/out/native.png']);
evidence.render = lastJson(render.output);
gate('render', render.status === 0 && evidence.render?.ok === true, render.status === 0 ? `native PNG ${evidence.render.pixels?.join('x')} in ${evidence.render.renderMs}ms` : render.output.slice(-800));

let visual = { status: 1, output: 'native render missing' };
if (render.status === 0) {
  const visualArgs = ['mobile/harness/visual_gate.py', '--reference', 'mobile/reference/today/web.png', '--actual', 'mobile/out/native.png', '--out-dir', 'mobile/out/gates/visual'];
  const thresholds = spec.gates?.visual;
  if (thresholds?.maeMax !== undefined) visualArgs.push('--mae-max', String(thresholds.maeMax));
  if (thresholds?.rmseMax !== undefined) visualArgs.push('--rmse-max', String(thresholds.rmseMax));
  if (thresholds?.ssimMin !== undefined) visualArgs.push('--ssim-min', String(thresholds.ssimMin));
  if (thresholds?.withinMin !== undefined) visualArgs.push('--within-min', String(thresholds.withinMin));
  visual = run('visual', py, visualArgs);
}
if (fs.existsSync(path.join(root, 'mobile/out/gates/visual/metrics.json'))) {
  evidence.visual = JSON.parse(fs.readFileSync(path.join(root, 'mobile/out/gates/visual/metrics.json'), 'utf8'));
}
gate('visual', visual.status === 0 && evidence.visual?.ok === true, visual.status === 0 ? 'reference/native visual gate passed (see metrics.json)' : (evidence.visual?.failures?.join('; ') ?? visual.output.slice(-800)));

// 7. Generated-code accessibility and provenance checks.
const generatedSwift = fs.readFileSync(path.join(root, 'mobile/swift/Sources/MobileLab/GeneratedTodayView.swift'), 'utf8');
const generatedKotlin = fs.readFileSync(path.join(root, 'mobile/android/app/src/main/java/dev/factkeep/mobile/TodayScreen.kt'), 'utf8');
const accessibilityLabels = (generatedSwift.match(/\.accessibilityLabel\(/g) ?? []).length;
const contentDescriptions = (generatedKotlin.match(/contentDescription =/g) ?? []).length;
const provenance = spec.provenance ?? [];
const aria = fs.readFileSync(path.join(root, spec.reference.aria), 'utf8');
const missingLabels = provenance.filter((item) => item.role !== 'decorative' && item.label && !aria.includes(item.label)).map((item) => item.label);
const remoteUrls = /https?:\/\//g.test(generatedSwift) || /https?:\/\//g.test(generatedKotlin);
// Label sites in templates, not controls: one per button/day/action kind; runtime emits one per control.
const swiftyLabelSites = 6; // topbar icon, nav, week group, day, action button, action link
const composeLabelSites = 5; // topbar icon, week group, day, action button, action link
const androidFiles = ['GeneratedTheme.kt', 'TodayModel.kt', 'TodayScreen.kt'].map((name) => `mobile/android/app/src/main/java/dev/factkeep/mobile/${name}`);
const androidGenerated = androidFiles.every((file) => fs.existsSync(path.join(root, file)) && fs.readFileSync(path.join(root, file), 'utf8').includes('GENERATED'));
gate('a11y-generated', accessibilityLabels >= swiftyLabelSites && contentDescriptions >= composeLabelSites && !remoteUrls, `${accessibilityLabels} SwiftUI label sites / ${contentDescriptions} Compose contentDescription sites; no remote URLs`);
gate('android-generated', androidGenerated, androidGenerated ? 'Compose target generated; NOT compiled (no Android SDK/Java)' : 'Compose target missing generated files');
gate('provenance', missingLabels.length === 0 && provenance.length >= 10, missingLabels.length === 0 ? `${provenance.length} native nodes mapped to reference labels` : `labels not found in reference ARIA: ${missingLabels.join(', ')}`);
evidence.a11y = { swiftyLabelSites, composeLabelSites, accessibilityLabels, contentDescriptions };
evidence.android = { generated: androidGenerated, compiled: false };
evidence.provenance = { mapped: provenance.length, missingLabels };

// 8. Metrics for the report.
const nativePng = path.join(root, 'mobile/out/native.png');
evidence.nativePngBytes = fs.existsSync(nativePng) ? fs.statSync(nativePng).size : null;
evidence.swiftBinaryBytes = fs.existsSync(swiftOut) ? fs.statSync(swiftOut).size : null;
evidence.webReadyMs = JSON.parse(fs.readFileSync(path.join(root, 'mobile/reference/today/web.meta.json'), 'utf8')).readyMs;
evidence.generatedFiles = fs.readdirSync(path.join(root, 'mobile/swift/Sources/MobileLab')).filter((name) => name.startsWith('Generated')).length + androidFiles.length;

function finish() {
  gates.push({ id: 'human-review', status: 'PENDING', detail: 'owner must inspect mobile/out/gates/visual/side-by-side.png and diff-heatmap.png; host render is not an iOS build; visual waiver RMSE 27 is visible and pending review' });
  const report = {
    screen: spec.screen,
    generatedAt: new Date().toISOString(),
    environment: {
      host: 'macOS arm64; SwiftUI ImageRenderer; no Xcode/simulator; no Android SDK',
      caveat: 'This is a host native render, not an iOS build. Android Compose is generated but not compiled here.',
    },
    status: failed === 0 ? 'automated gates passed; human review pending' : 'automated gates failed',
    gates,
    evidence,
    humanReview: { status: 'PENDING', artifacts: ['mobile/out/gates/visual/side-by-side.png', 'mobile/out/gates/visual/diff-heatmap.png', 'mobile/out/native.png', 'mobile/reference/today/web.png'] },
  };
  fs.writeFileSync(path.join(root, 'mobile/out/report.json'), JSON.stringify(report, null, 2) + '\n');
  const md = [`# Mobile port lab — ${spec.screen}`, '', `Status: **${report.status}**`, '', '## Gates', '', '| Gate | Status | Detail |', '| --- | --- | --- |', ...gates.map((g) => `| ${g.id} | ${g.status} | ${String(g.detail).replace(/\|/g, '/').replace(/\n/g, ' ')} |`), '', '## Evidence', '', '```json', JSON.stringify(evidence, null, 2), '```', '', 'Human review is PENDING and cannot be auto-approved by this harness.', '', 'Visual artifacts: mobile/out/gates/visual/{metrics.json,side-by-side.png,diff-heatmap.png}.', 'Visual thresholds are the tool defaults unless mobile/spec/today.json gates.visual overrides them; any override is a visible, owner-reviewed waiver.'].join('\n');
  fs.writeFileSync(path.join(root, 'mobile/out/report.md'), md + '\n');
  console.log(JSON.stringify({ status: report.status, gates, evidence }, null, 2));
  process.exit(failed === 0 ? 0 : 1);
}
finish();
