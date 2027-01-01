# Mobile port lab — today

Status: **automated gates passed; human review pending**

## Gates

| Gate | Status | Detail |
| --- | --- | --- |
| generate | PASS | spec -> SwiftUI + Compose generated |
| reference-contract | PASS | reference package + Today DOM labels verified |
| core-tests | PASS | 4 tests: model derivation, sanitization, errors, C ABI |
| core-build | PASS | factkeep-mobile-core staticlib built |
| swift-build | PASS | host SwiftUI executable linked Rust staticlib |
| behavior | PASS | native model matches Today contract |
| render | PASS | native PNG 780x1688 in 79ms |
| visual | PASS | reference/native visual gate passed (see metrics.json) |
| a11y-generated | PASS | 6 SwiftUI label sites / 5 Compose contentDescription sites; no remote URLs |
| android-generated | PASS | Compose target generated; NOT compiled (no Android SDK/Java) |
| provenance | PASS | 13 native nodes mapped to reference labels |
| human-review | PENDING | owner must inspect mobile/out/gates/visual/side-by-side.png and diff-heatmap.png; host render is not an iOS build; visual waiver RMSE 27 is visible and pending review |

## Evidence

```json
{
  "reference": null,
  "coreArchiveBytes": 178493664,
  "behavior": {
    "actions": 2,
    "days": 8,
    "ok": true,
    "sections": 3,
    "selectedDayIndex": 1
  },
  "render": {
    "bytes": 110577,
    "ok": true,
    "out": "mobile/out/native.png",
    "pixels": [
      780,
      1688
    ],
    "renderMs": 79
  },
  "visual": {
    "tool": "visual_gate.py",
    "version": "1.0.0",
    "ok": true,
    "verdict": "pass",
    "dimensions": {
      "reference": [
        780,
        1688
      ],
      "actual": [
        780,
        1688
      ],
      "expected": [
        780,
        1688
      ],
      "comparison": [
        780,
        1688
      ],
      "match": true,
      "referenceResized": false
    },
    "reference": {
      "path": "mobile/reference/today/web.png",
      "sha256": "a9454fa0524d63aca3f82d70abc4239033d85be7f957d49af123d754a1f1a636",
      "bytes": 80431,
      "width": 780,
      "height": 1688,
      "mode": "RGB",
      "alphaCompositedOverWhite": false
    },
    "actual": {
      "path": "mobile/out/native.png",
      "sha256": "6bcd6cbb78485a4364993ef307aaee2a12a451076cd3a52606b86ada3c4c88df",
      "bytes": 110577,
      "width": 780,
      "height": 1688,
      "mode": "RGBA",
      "alphaCompositedOverWhite": true
    },
    "alphaCompositing": "alpha channels are composited over white before comparison",
    "thresholds": {
      "maeMax": 6,
      "rmseMax": 27,
      "ssimMin": 0.9,
      "withinMin": 0.9,
      "tolerance": 24,
      "regionsGated": true,
      "quadrantsGated": false,
      "contentMaeMax": 90,
      "contentWithinMin": 0.35,
      "contentThreshold": 8,
      "alignMaxShift": 0,
      "alignGated": true,
      "toleranceOutOf": 255
    },
    "metrics": {
      "pixels": 1316640,
      "mae": 4.459596,
      "rmse": 26.697197,
      "withinTolerance": 0.966603,
      "tolerance": 24,
      "ssim": 0.934762,
      "maxChannelDiff": 225
    },
    "content": {
      "background": [
        255,
        255,
        255
      ],
      "threshold": 8,
      "pixels": 71325,
      "fraction": 0.054172,
      "mae": 49.667545,
      "rmse": 86.905877,
      "withinTolerance": 0.601725
    },
    "alignment": {
      "bestShift": [
        0,
        0
      ],
      "bestShiftReduced": [
        0,
        0
      ],
      "residualMae": 3.6798,
      "downsample": 2,
      "searchRadius": 8,
      "maxShift": 0,
      "enabled": true,
      "method": "grayscale, BOX-downsampled x2, Gaussian blur 0.6; minimize overlap MAE over shifts within +/-8 comparison px; positive means actual content sits down/right of reference"
    },
    "checks": [
      {
        "id": "global.mae",
        "scope": "global",
        "metric": "mae",
        "value": 4.459596,
        "op": "<=",
        "limit": 6,
        "ok": true
      },
      {
        "id": "global.rmse",
        "scope": "global",
        "metric": "rmse",
        "value": 26.697197,
        "op": "<=",
        "limit": 27,
        "ok": true
      },
      {
        "id": "global.ssim",
        "scope": "global",
        "metric": "ssim",
        "value": 0.934762,
        "op": ">=",
        "limit": 0.9,
        "ok": true
      },
      {
        "id": "global.withinTolerance",
        "scope": "global",
        "metric": "withinTolerance",
        "value": 0.966603,
        "op": ">=",
        "limit": 0.9,
        "ok": true
      },
      {
        "id": "global.contentMae",
        "scope": "global",
        "metric": "content.mae",
        "value": 49.667545,
        "op": "<=",
        "limit": 90,
        "ok": true
      },
      {
        "id": "global.contentWithinTolerance",
        "scope": "global",
        "metric": "content.withinTolerance",
        "value": 0.601725,
        "op": ">=",
        "limit": 0.35,
        "ok": true
      },
      {
        "id": "global.alignX",
        "scope": "global",
        "metric": "alignment.bestShift.x",
        "value": 0,
        "op": "abs <=",
        "limit": 0,
        "ok": true
      },
      {
        "id": "global.alignY",
        "scope": "global",
        "metric": "alignment.bestShift.y",
        "value": 0,
        "op": "abs <=",
        "limit": 0,
        "ok": true
      }
    ],
    "failures": [],
    "quadrants": [
      {
        "name": "top-left",
        "rect": [
          0,
          0,
          390,
          844
        ],
        "metrics": {
          "pixels": 329160,
          "mae": 9.126364,
          "rmse": 39.334191,
          "withinTolerance": 0.934536,
          "tolerance": 24,
          "ssim": 0.874962,
          "maxChannelDiff": 225
        }
      },
      {
        "name": "top-right",
        "rect": [
          390,
          0,
          390,
          844
        ],
        "metrics": {
          "pixels": 329160,
          "mae": 3.856674,
          "rmse": 25.343008,
          "withinTolerance": 0.972545,
          "tolerance": 24,
          "ssim": 0.948648,
          "maxChannelDiff": 225
        }
      },
      {
        "name": "bottom-left",
        "rect": [
          0,
          844,
          390,
          844
        ],
        "metrics": {
          "pixels": 329160,
          "mae": 3.56871,
          "rmse": 22.256978,
          "withinTolerance": 0.970352,
          "tolerance": 24,
          "ssim": 0.940678,
          "maxChannelDiff": 225
        }
      },
      {
        "name": "bottom-right",
        "rect": [
          390,
          844,
          390,
          844
        ],
        "metrics": {
          "pixels": 329160,
          "mae": 1.286638,
          "rmse": 12.889596,
          "withinTolerance": 0.988978,
          "tolerance": 24,
          "ssim": 0.975481,
          "maxChannelDiff": 155
        }
      }
    ],
    "regions": [],
    "ssimMethod": "luminance SSIM (BT.601: 0.299R + 0.587G + 0.114B), 11x11 Gaussian window sigma=1.5, C1=(0.01*255)^2, C2=(0.03*255)^2, mean over all pixels",
    "heatmap": {
      "gain": 4,
      "scale": "per-pixel mean |RGB delta| x gain clamped to 0..255, magma-like ramp"
    },
    "artifacts": {
      "metrics": "metrics.json",
      "diffHeatmap": "diff-heatmap.png",
      "sideBySide": "side-by-side.png"
    },
    "outDir": "mobile/out/gates/visual"
  },
  "a11y": {
    "swiftyLabelSites": 6,
    "composeLabelSites": 5,
    "accessibilityLabels": 6,
    "contentDescriptions": 5
  },
  "android": {
    "generated": true,
    "compiled": false
  },
  "provenance": {
    "mapped": 13,
    "missingLabels": []
  },
  "nativePngBytes": 110577,
  "swiftBinaryBytes": 39775184,
  "webReadyMs": 2308,
  "generatedFiles": 6
}
```

Human review is PENDING and cannot be auto-approved by this harness.

Visual artifacts: mobile/out/gates/visual/{metrics.json,side-by-side.png,diff-heatmap.png}.
Visual thresholds are the tool defaults unless mobile/spec/today.json gates.visual overrides them; any override is a visible, owner-reviewed waiver.
