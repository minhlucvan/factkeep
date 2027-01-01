#!/usr/bin/env node
// Generates the Swift and Kotlin token tables from mobile/design/tokens.json (single source).
// Usage: node mobile/harness/design-tokens.mjs          (write both generated files)
//        node mobile/harness/design-tokens.mjs --check  (exit 1 if a generated file is stale)
// The generated files are read by hand-written theme wrappers (Swift Theme.swift, Kotlin
// FactkeepTokens.kt); do not edit the generated files by hand.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const tokensPath = path.join(root, 'mobile/design/tokens.json');
const tokens = JSON.parse(fs.readFileSync(tokensPath, 'utf8'));
const checkOnly = process.argv.includes('--check');
const problems = [];
function need(cond, msg) { if (!cond) problems.push(msg); }
need(tokens && tokens.name === 'factkeep-mobile', 'tokens.json: name must be factkeep-mobile');
need(tokens.version === 1, 'tokens.json: version must be 1');
for (const theme of ['light', 'dark']) for (const k of Object.keys(tokens.color[theme])) need(/^#[0-9A-Fa-f]{6}$/.test(tokens.color[theme][k]), 'bad colour ' + theme + '.' + k);
need(tokens.color.light && tokens.color.dark && Object.keys(tokens.color.light).length === Object.keys(tokens.color.dark).length, 'palette key mismatch');
need(Array.isArray(tokens.type) && tokens.type.length > 10, 'type roles missing');
if (problems.length) { console.error('design-tokens: ' + problems.join('; ')); process.exit(1); }

const hex = (s) => s.replace('#', '').toUpperCase();
const num = (n) => (Number.isInteger(n) ? String(n) : String(n));
const swiftNum = (n) => (Number.isInteger(n) ? String(n) : String(n));
const metricPairs = [];
for (const [k, v] of Object.entries(tokens.spacing || {})) metricPairs.push(['spacing.' + k, v]);
for (const [k, v] of Object.entries(tokens.radius || {})) metricPairs.push(['radius.' + k, v]);
for (const [k, v] of Object.entries(tokens.size || {})) metricPairs.push(['size.' + k, v]);
for (const [plat, vals] of Object.entries(tokens.platform || {})) for (const [k, v] of Object.entries(vals)) metricPairs.push(['platform.' + plat + '.' + k, v]);

// ---------------- Swift ----------------
const sw = [];
sw.push('// GENERATED FILE — do not edit. Source: mobile/design/tokens.json');
sw.push('// Regenerate: node mobile/harness/design-tokens.mjs   Verify: node mobile/harness/design-tokens.mjs --check');
sw.push('// Read by Theme.swift (FKP / FKType / FKMetrics / FKMotion). The design system handbook is mobile/design/system.md.');
sw.push('import SwiftUI');
sw.push('');
sw.push('enum FKGenerated {');
sw.push('    struct TypeRole {');
sw.push('        let name: String');
sw.push('        let size: CGFloat');
sw.push('        let lineHeight: CGFloat');
sw.push('        let weight: Int');
sw.push('        let tracking: CGFloat');
sw.push('        let family: String');
sw.push('        let tnum: Bool');
sw.push('    }');
sw.push('    static let paletteLight: [String: UInt32] = [');
for (const [k, v] of Object.entries(tokens.color.light)) sw.push('        "' + k + '": 0x' + hex(v) + ',');
sw.push('    ]');
sw.push('    static let paletteDark: [String: UInt32] = [');
for (const [k, v] of Object.entries(tokens.color.dark)) sw.push('        "' + k + '": 0x' + hex(v) + ',');
sw.push('    ]');
sw.push('    static let metrics: [String: CGFloat] = [');
for (const [k, v] of metricPairs) sw.push('        "' + k + '": ' + swiftNum(v) + ',');
sw.push('    ]');
sw.push('    static let motion: [String: Double] = [');
for (const [k, v] of Object.entries(tokens.motion || {})) sw.push('        "' + k + '": ' + swiftNum(v) + ',');
sw.push('    ]');
sw.push('    static let scrimAlpha: [String: Double] = ["light": ' + tokens.alpha.scrim.light + ', "dark": ' + tokens.alpha.scrim.dark + ']');
sw.push('    static let shadowAlpha: [String: Double] = ["light": ' + tokens.alpha.shadow.light + ', "dark": ' + tokens.alpha.shadow.dark + ']');
sw.push('    static let type: [TypeRole] = [');
for (const r of tokens.type) sw.push('        TypeRole(name: "' + r.name + '", size: ' + r.size + ', lineHeight: ' + r.lineHeight + ', weight: ' + r.weight + ', tracking: ' + r.tracking + ', family: "' + r.family + '", tnum: ' + r.tnum + '),');
sw.push('    ]');
sw.push('}');
sw.push('');
const swiftOut = sw.join('\n');

// ---------------- Kotlin ----------------
const kt = [];
kt.push('package dev.factkeep.mobile.mvp.ui.theme');
kt.push('');
kt.push('// GENERATED FILE — do not edit. Source: mobile/design/tokens.json');
kt.push('// Regenerate: node mobile/harness/design-tokens.mjs   Verify: node mobile/harness/design-tokens.mjs --check');
kt.push('// Read by FactkeepTokens.kt (FkPalette / FkSpace / FkRadius / FkSize / FkType). The design system handbook is mobile/design/system.md.');
kt.push('object FkGenerated {');
kt.push('    data class TypeRole(');
kt.push('        val name: String,');
kt.push('        val size: Float,');
kt.push('        val lineHeight: Float,');
kt.push('        val weight: Int,');
kt.push('        val tracking: Float,');
kt.push('        val family: String,');
kt.push('        val tnum: Boolean,');
kt.push('    )');
kt.push('');
const kHex = (s) => '0xFF' + hex(s) + 'L';
kt.push('    val paletteLight: Map<String, Long> = mapOf(');
for (const [k, v] of Object.entries(tokens.color.light)) kt.push('        "' + k + '" to ' + kHex(v) + ',');
kt.push('    )');
kt.push('    val paletteDark: Map<String, Long> = mapOf(');
for (const [k, v] of Object.entries(tokens.color.dark)) kt.push('        "' + k + '" to ' + kHex(v) + ',');
kt.push('    )');
kt.push('    val metrics: Map<String, Float> = mapOf(');
for (const [k, v] of metricPairs) kt.push('        "' + k + '" to ' + swiftNum(v) + 'f,');
kt.push('    )');
kt.push('    val motion: Map<String, Float> = mapOf(');
for (const [k, v] of Object.entries(tokens.motion || {})) kt.push('        "' + k + '" to ' + swiftNum(v) + 'f,');
kt.push('    )');
kt.push('    val scrimAlpha: Pair<Float, Float> = ' + tokens.alpha.scrim.light + 'f to ' + tokens.alpha.scrim.dark + 'f');
kt.push('    val shadowAlpha: Pair<Float, Float> = ' + tokens.alpha.shadow.light + 'f to ' + tokens.alpha.shadow.dark + 'f');
kt.push('    val type: List<TypeRole> = listOf(');
for (const r of tokens.type) kt.push('        TypeRole("' + r.name + '", ' + r.size + 'f, ' + r.lineHeight + 'f, ' + r.weight + ', ' + r.tracking + 'f, "' + r.family + '", ' + r.tnum + '),');
kt.push('    )');
kt.push('}');
kt.push('');
const kotlinOut = kt.join('\n');

const targets = [[tokens.generated.swift, swiftOut], [tokens.generated.kotlin, kotlinOut]];
let stale = 0;
for (const [rel, content] of targets) {
  const abs = path.join(root, rel);
  const existing = fs.existsSync(abs) ? fs.readFileSync(abs, 'utf8') : null;
  if (checkOnly) {
    if (existing !== content) { stale += 1; console.log('STALE  ' + rel); } else { console.log('ok     ' + rel); }
  } else {
    fs.mkdirSync(path.dirname(abs), { recursive: true });
    fs.writeFileSync(abs, content);
    console.log('wrote  ' + rel);
  }
}
if (checkOnly) {
  console.log(stale === 0 ? 'design-tokens: in sync (' + targets.length + ' files)' : 'design-tokens: ' + stale + ' stale file(s); run node mobile/harness/design-tokens.mjs');
  process.exit(stale === 0 ? 0 : 1);
}
console.log('design-tokens: generated ' + targets.length + ' files from mobile/design/tokens.json (' + tokens.type.length + ' type roles, ' + metricPairs.length + ' metrics, ' + Object.keys(tokens.color.light).length + ' colours x 2 themes)');