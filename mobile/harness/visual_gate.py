#!/usr/bin/env python3
"""Reference-vs-native visual gate for the Factkeep mobile port lab.

Compares a web reference screenshot with a native render at the same size,
writes machine-readable metrics plus reviewable diff artifacts, and exits
non-zero when the images do not match closely enough.

What is measured (8-bit sRGB; alpha is composited over white)
-------------------------------------------------------------
  mae               mean absolute error over all R,G,B channel values, 0..255.
  rmse              root mean squared error over all R,G,B channel values, 0..255.
  withinTolerance   fraction of pixels whose largest per-channel absolute
                    difference is <= --tolerance (default 24/255).
  ssim              global luminance SSIM: BT.601 luma, 11x11 Gaussian window
                    (sigma=1.5), C1=(0.01*255)^2, C2=(0.03*255)^2, averaged over
                    all pixels. 1.0 is identical; lower is worse.
  content           error metrics restricted to foreground pixels: reference
                    pixels whose largest per-channel distance from the reference's
                    dominant background colour exceeds --content-threshold
                    (default 8). On a mostly-white screen this is where the text
                    and icons are; a blank frame fails here even when its
                    whole-frame MAE looks small.
  alignment         best global integer translation of the actual image that
                    minimises overlap MAE on grayscale, BOX-downsampled x2 (x1
                    for images under 400 px) and Gaussian-blurred 0.6. A shift
                    beyond --align-max-shift (default 0) fails. Alignment ignores
                    glyph antialiasing, so it catches a 2 px shift that whole-frame
                    RMSE can miss under a font-related RMSE waiver.
  quadrants         the same error metrics per image quadrant. Diagnostic only.
  --region          extra named rectangles, gated on MAE/RMSE/SSIM/within with the
                    same thresholds as the full frame.

Default gate (pass = every gated check holds)
---------------------------------------------
  MAE                    <= 6.0 / 255   broad colour, alpha or density drift
  RMSE                   <= 16.0 / 255  concentrated error such as misplaced text
  SSIM                   >= 0.90        layout and structure
  withinTolerance        >= 0.90        at least 90% of pixels within 24/255
  contentMae             <= 90.0 / 255  foreground text/icons must actually render
  contentWithinTolerance >= 0.35        at least 35% of reference foreground pixels
                                         within 24/255 per channel
  alignment shift        <= 0 px        layout must not be translated
  tolerance              = 24 / 255     per-pixel tolerance for withinTolerance
  content-threshold      = 8 / 255      distance from background that marks foreground
  (regions, when given, add gated MAE/RMSE/SSIM/within checks with the same limits)

Why these defaults: an identical image scores MAE 0, RMSE 0, SSIM 1.0,
withinTolerance 1.0 and contentMae 0. RMSE is deliberately strict: it catches a
2 px shift and a blank frame. It is NOT calibrated for cross-renderer text: a
faithful SwiftUI render with system fonts can score RMSE 25-32 because glyph
antialiasing and weight differ from the web font, even while MAE is under 6,
SSIM is above 0.90 and the layout aligns. Keep the default honest and record a
per-screen override in the screen spec when that happens; do not silently
loosen it. Content and alignment checks let a screen raise the RMSE ceiling for
known font differences without accepting a blank or shifted render. See
mobile/reference/today/gate-selftest.json for the self-test.

Today calibration (first lab slice): the reviewed native host render scores
MAE 4.46, RMSE 26.70, SSIM 0.935, within 0.967, content MAE 49.67 / 0.602
within, alignment (0,0). mobile/spec/today.json therefore sets rmseMax 27
instead of the default 16; every other default stays in force. Under that
override a 2 px shifted render still fails (alignment, and RMSE 26.96-30.14)
and a blank-white frame still fails (MAE 6.09 / RMSE 32.5 / content MAE 112.32 /
content within 0.151). The override is a documented waiver, not a change to
the default, and human review of side-by-side.png and diff-heatmap.png is
still required.

Dimensions
-----------
  Without --width/--height the actual image must be exactly the reference's
  native size. With both flags, that size becomes the comparison canvas: the
  reference is resized (Lanczos) to it and the actual image must already be
  exactly that size. A dimension mismatch is always a hard failure.

  --region name=x,y,w,h   repeatable; pixels in comparison-canvas space,
                          origin top-left. `name=` is optional. Coordinates
                          must lie inside the comparison canvas. Regions are
                          compared in addition to the full frame (they do not
                          replace it) and each must pass the same thresholds.
                          Quadrants are always reported, but are not gated.

Artifacts (written into --out-dir; these three names are overwritten)
---------------------------------------------------------------------
  metrics.json        the same report printed to stdout
  diff-heatmap.png    per-pixel mean |RGB delta| x --heatmap-gain (default 4),
                      clamped to 0..255 and mapped through a magma-like ramp;
                      black = identical, bright yellow = large difference
  side-by-side.png    reference | actual, with labelled header

Exit codes
----------
  0  pass
  1  gate failure (threshold failure or dimension mismatch)
  2  usage, input or decoding error

Usage
-----
  BUNDLED_PY=<runtime python with PIL + numpy, supplied by the harness>
  $BUNDLED_PY mobile/harness/visual_gate.py \
      --reference mobile/reference/today/web.png \
      --actual build/today.png --out-dir build/visual-gate/today
"""

from __future__ import annotations

import argparse
import hashlib
import io
import json
import math
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

TOOL = "visual_gate.py"
VERSION = "1.0.0"
PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"
ARTIFACT_METRICS = "metrics.json"
ARTIFACT_HEATMAP = "diff-heatmap.png"
ARTIFACT_SIDE_BY_SIDE = "side-by-side.png"

DEFAULT_MAE_MAX = 6.0
DEFAULT_RMSE_MAX = 16.0
DEFAULT_SSIM_MIN = 0.90
DEFAULT_WITHIN_MIN = 0.90
DEFAULT_TOLERANCE = 24
DEFAULT_HEATMAP_GAIN = 4.0
DEFAULT_CONTENT_MAE_MAX = 90.0
DEFAULT_CONTENT_WITHIN_MIN = 0.35
DEFAULT_CONTENT_THRESHOLD = 8
DEFAULT_ALIGN_MAX_SHIFT = 0

SSIM_METHOD = (
    "luminance SSIM (BT.601: 0.299R + 0.587G + 0.114B), 11x11 Gaussian window "
    "sigma=1.5, C1=(0.01*255)^2, C2=(0.03*255)^2, mean over all pixels"
)

# Magma-like sequential ramp: black (no difference) -> yellow (large difference).
HEATMAP_STOPS = np.array(
    [
        [0, 0, 4],
        [20, 14, 54],
        [52, 12, 104],
        [89, 15, 137],
        [126, 30, 148],
        [163, 45, 142],
        [200, 60, 127],
        [231, 83, 112],
        [249, 113, 101],
        [253, 148, 103],
        [254, 185, 118],
        [253, 222, 146],
        [252, 253, 191],
    ],
    dtype=np.float64,
)


class GateError(Exception):
    """Usage, input or decoding error (exit code 2)."""

    def __init__(self, code: str, message: str, exit_code: int = 2):
        super().__init__(message)
        self.code = code
        self.message = message
        self.exit_code = exit_code


# --------------------------------------------------------------------------- #
# Input loading
# --------------------------------------------------------------------------- #


def load_png(path: str):
    """Load a PNG as an RGB uint8 array; composite alpha over white."""
    p = Path(path)
    if not p.exists():
        raise GateError("input_missing", f"Input file does not exist: {path}")
    if not p.is_file():
        raise GateError("input_not_file", f"Input path is not a regular file: {path}")
    raw = p.read_bytes()
    if not raw:
        raise GateError("input_empty", f"Input file is empty: {path}")
    if not raw.startswith(PNG_SIGNATURE):
        raise GateError("not_png", f"Input is not a PNG (bad signature): {path}")
    sha256 = hashlib.sha256(raw).hexdigest()
    try:
        with Image.open(io.BytesIO(raw)) as im:
            if im.format != "PNG":
                raise GateError("not_png", f"Input is not a PNG ({im.format}): {path}")
            im.load()
            native_mode = im.mode
            has_alpha = im.mode in ("RGBA", "LA") or (
                im.mode == "P" and "transparency" in im.info
            )
            if has_alpha:
                rgba = im.convert("RGBA")
                canvas = Image.new("RGBA", rgba.size, (255, 255, 255, 255))
                rgb = Image.alpha_composite(canvas, rgba).convert("RGB")
            else:
                rgb = im.convert("RGB")
            width, height = rgb.size
            arr = np.asarray(rgb, dtype=np.uint8).copy()
    except GateError:
        raise
    except Exception as error:  # PIL raises a variety of decode errors
        raise GateError("image_decode_failed", f"Cannot decode {path}: {error}")
    if arr.ndim != 3 or arr.shape[2] != 3:
        raise GateError("image_decode_failed", f"Unexpected decoded shape for {path}: {arr.shape}")
    info = {
        "path": str(path),
        "sha256": sha256,
        "bytes": len(raw),
        "width": width,
        "height": height,
        "mode": native_mode,
        "alphaCompositedOverWhite": bool(has_alpha),
    }
    return arr, info


# --------------------------------------------------------------------------- #
# Metrics
# --------------------------------------------------------------------------- #


def _gaussian_kernel(size: int = 11, sigma: float = 1.5) -> np.ndarray:
    axis = np.arange(size, dtype=np.float64) - (size - 1) / 2.0
    kernel = np.exp(-(axis * axis) / (2.0 * sigma * sigma))
    return kernel / kernel.sum()


GAUSS_KERNEL = _gaussian_kernel()


def _pad_reflect(img: np.ndarray, pad: int, axis: int) -> np.ndarray:
    pad_width = [(0, 0), (0, 0)]
    pad_width[axis] = (pad, pad)
    try:
        return np.pad(img, pad_width, mode="reflect")
    except ValueError:
        # Very small regions: reflect is undefined, edge replication is fine.
        return np.pad(img, pad_width, mode="edge")


def _gaussian_blur(img: np.ndarray) -> np.ndarray:
    """Separable 11x11 Gaussian blur with reflect padding (float64)."""
    height, width = img.shape
    radius = len(GAUSS_KERNEL) // 2
    padded = _pad_reflect(img, radius, axis=1)
    horizontal = np.zeros((height, width), dtype=np.float64)
    for offset, weight in enumerate(GAUSS_KERNEL):
        horizontal += weight * padded[:, offset : offset + width]
    padded = _pad_reflect(horizontal, radius, axis=0)
    out = np.zeros((height, width), dtype=np.float64)
    for offset, weight in enumerate(GAUSS_KERNEL):
        out += weight * padded[offset : offset + height, :]
    return out


def luminance(rgb: np.ndarray) -> np.ndarray:
    """BT.601 luma in 0..255 (float64)."""
    return 0.299 * rgb[..., 0] + 0.587 * rgb[..., 1] + 0.114 * rgb[..., 2]


def ssim_luminance(reference: np.ndarray, actual: np.ndarray) -> float:
    """Global mean SSIM on luminance, computed on the given crop."""
    luma_ref = luminance(reference)
    luma_act = luminance(actual)
    mu_ref = _gaussian_blur(luma_ref)
    mu_act = _gaussian_blur(luma_act)
    var_ref = _gaussian_blur(luma_ref * luma_ref) - mu_ref * mu_ref
    var_act = _gaussian_blur(luma_act * luma_act) - mu_act * mu_act
    cov = _gaussian_blur(luma_ref * luma_act) - mu_ref * mu_act
    c1 = (0.01 * 255.0) ** 2
    c2 = (0.03 * 255.0) ** 2
    numerator = (2.0 * mu_ref * mu_act + c1) * (2.0 * cov + c2)
    denominator = (mu_ref * mu_ref + mu_act * mu_act + c1) * (var_ref + var_act + c2)
    ssim_map = numerator / denominator
    return float(np.mean(ssim_map))


def estimate_background(rgb: np.ndarray) -> list:
    """Most frequent RGB triple; treated as the screen's dominant background."""
    flat = rgb.reshape(-1, 3)
    packed = (
        (flat[:, 0].astype(np.uint32) << 16)
        | (flat[:, 1].astype(np.uint32) << 8)
        | flat[:, 2].astype(np.uint32)
    )
    values, counts = np.unique(packed, return_counts=True)
    value = int(values[int(np.argmax(counts))])
    return [(value >> 16) & 255, (value >> 8) & 255, value & 255]


def content_metrics(
    reference: np.ndarray,
    actual: np.ndarray,
    background: list,
    threshold: int,
    tolerance: int,
) -> dict:
    """Error metrics over reference pixels that stand out from the background."""
    distance = np.max(
        np.abs(reference.astype(np.int16) - np.asarray(background, dtype=np.int16)),
        axis=2,
    )
    mask = distance > threshold
    pixels = int(mask.sum())
    total = int(reference.shape[0] * reference.shape[1])
    content = {
        "background": [int(channel) for channel in background],
        "threshold": int(threshold),
        "pixels": pixels,
        "fraction": round(pixels / total, 6) if total else 0.0,
        "mae": None,
        "rmse": None,
        "withinTolerance": None,
    }
    if pixels == 0:
        return content
    diff = np.abs(reference[mask].astype(np.float64) - actual[mask].astype(np.float64))
    content.update(
        {
            "mae": round6(float(np.mean(diff))),
            "rmse": round6(float(np.sqrt(np.mean(diff * diff)))),
            "withinTolerance": round6(
                float(np.mean(np.max(diff, axis=1) <= tolerance))
            ),
        }
    )
    return content


def _gray_small(rgb: np.ndarray, factor: int) -> np.ndarray:
    image = Image.fromarray(rgb, mode="RGB").convert("L")
    if factor > 1:
        image = image.resize(
            (max(1, image.width // factor), max(1, image.height // factor)),
            Image.Resampling.BOX,
        )
    image = image.filter(ImageFilter.GaussianBlur(0.6))
    return np.asarray(image, dtype=np.float64)


def alignment_estimate(reference: np.ndarray, actual: np.ndarray, max_shift: int) -> dict:
    """Find the integer translation of the actual image that best matches the reference.

    Positive bestShift means the actual content sits that many comparison pixels
    down/right of the reference. The estimate is always reported; gating is
    disabled when max_shift is negative.
    """
    factor = 2 if min(reference.shape[:2]) >= 400 else 1
    ref_small = _gray_small(reference, factor)
    act_small = _gray_small(actual, factor)
    height, width = ref_small.shape
    radius = max(1, math.ceil(max(max_shift, 0) / factor) + 4)
    radius = min(radius, 12)
    best = None
    for dy in range(-radius, radius + 1):
        for dx in range(-radius, radius + 1):
            y0, y1 = max(0, -dy), min(height, height - dy)
            x0, x1 = max(0, -dx), min(width, width - dx)
            if y1 - y0 < 8 or x1 - x0 < 8:
                continue
            residual = float(
                np.mean(
                    np.abs(
                        ref_small[y0:y1, x0:x1]
                        - act_small[y0 + dy : y1 + dy, x0 + dx : x1 + dx]
                    )
                )
            )
            if best is None or residual < best[0]:
                best = (residual, dx, dy)
    if best is None:
        return {
            "bestShift": [0, 0],
            "bestShiftReduced": [0, 0],
            "residualMae": None,
            "downsample": factor,
            "searchRadius": radius * factor,
            "maxShift": max_shift,
            "enabled": False,
            "method": "alignment could not be estimated (image too small)",
        }
    residual, dx, dy = best
    return {
        "bestShift": [dx * factor, dy * factor],
        "bestShiftReduced": [dx, dy],
        "residualMae": round6(residual),
        "downsample": factor,
        "searchRadius": radius * factor,
        "maxShift": max_shift,
        "enabled": max_shift >= 0,
        "method": (
            f"grayscale, BOX-downsampled x{factor}, Gaussian blur 0.6; minimize "
            f"overlap MAE over shifts within +/-{radius * factor} comparison px; "
            "positive means actual content sits down/right of reference"
        ),
    }


def round6(value: float) -> float:
    return round(float(value), 6)


def error_metrics(reference: np.ndarray, actual: np.ndarray, tolerance: int) -> dict:
    """Error and structural metrics for two same-sized RGB uint8 crops."""
    if reference.shape != actual.shape:
        raise GateError("region_shape", "Internal error: metric crops differ in shape")
    height, width = reference.shape[:2]
    diff = reference.astype(np.float64) - actual.astype(np.float64)
    abs_diff = np.abs(diff)
    mae = float(np.mean(abs_diff))
    rmse = float(np.sqrt(np.mean(diff * diff)))
    max_channel = float(np.max(abs_diff)) if abs_diff.size else 0.0
    per_pixel_max = np.max(abs_diff, axis=2) if abs_diff.size else np.zeros((height, width))
    within = float(np.mean(per_pixel_max <= tolerance)) if per_pixel_max.size else 1.0
    ssim = ssim_luminance(reference, actual)
    return {
        "pixels": int(width * height),
        "mae": round6(mae),
        "rmse": round6(rmse),
        "withinTolerance": round6(within),
        "tolerance": int(tolerance),
        "ssim": round6(ssim),
        "maxChannelDiff": round6(max_channel),
    }


def threshold_checks(scope: str, metrics: dict, thresholds: dict) -> list:
    checks = [
        {
            "id": f"{scope}.mae",
            "scope": scope,
            "metric": "mae",
            "value": metrics["mae"],
            "op": "<=",
            "limit": thresholds["maeMax"],
            "ok": metrics["mae"] <= thresholds["maeMax"],
        },
        {
            "id": f"{scope}.rmse",
            "scope": scope,
            "metric": "rmse",
            "value": metrics["rmse"],
            "op": "<=",
            "limit": thresholds["rmseMax"],
            "ok": metrics["rmse"] <= thresholds["rmseMax"],
        },
        {
            "id": f"{scope}.ssim",
            "scope": scope,
            "metric": "ssim",
            "value": metrics["ssim"],
            "op": ">=",
            "limit": thresholds["ssimMin"],
            "ok": metrics["ssim"] >= thresholds["ssimMin"],
        },
        {
            "id": f"{scope}.withinTolerance",
            "scope": scope,
            "metric": "withinTolerance",
            "value": metrics["withinTolerance"],
            "op": ">=",
            "limit": thresholds["withinMin"],
            "ok": metrics["withinTolerance"] >= thresholds["withinMin"],
        },
    ]
    return checks


def describe_failure(check: dict) -> str:
    if check["op"] == "abs <=":
        return f"{check['id']}: |{check['metric']}| {abs(check['value'])} > limit {check['limit']} failed"
    return f"{check['id']}: {check['metric']} {check['value']} {check['op']} limit {check['limit']} failed"


def content_threshold_checks(content: dict, thresholds: dict) -> list:
    if not content.get("pixels"):
        return []
    return [
        {
            "id": "global.contentMae",
            "scope": "global",
            "metric": "content.mae",
            "value": content["mae"],
            "op": "<=",
            "limit": thresholds["contentMaeMax"],
            "ok": content["mae"] <= thresholds["contentMaeMax"],
        },
        {
            "id": "global.contentWithinTolerance",
            "scope": "global",
            "metric": "content.withinTolerance",
            "value": content["withinTolerance"],
            "op": ">=",
            "limit": thresholds["contentWithinMin"],
            "ok": content["withinTolerance"] >= thresholds["contentWithinMin"],
        },
    ]


def alignment_threshold_checks(alignment: dict) -> list:
    if not alignment.get("enabled"):
        return []
    limit = alignment["maxShift"]
    dx, dy = alignment["bestShift"]
    return [
        {
            "id": "global.alignX",
            "scope": "global",
            "metric": "alignment.bestShift.x",
            "value": dx,
            "op": "abs <=",
            "limit": limit,
            "ok": abs(dx) <= limit,
        },
        {
            "id": "global.alignY",
            "scope": "global",
            "metric": "alignment.bestShift.y",
            "value": dy,
            "op": "abs <=",
            "limit": limit,
            "ok": abs(dy) <= limit,
        },
    ]


def quadrant_rects(width: int, height: int) -> list:
    x_mid = width // 2
    y_mid = height // 2
    rects = [
        ("top-left", (0, 0, x_mid, y_mid)),
        ("top-right", (x_mid, 0, width - x_mid, y_mid)),
        ("bottom-left", (0, y_mid, x_mid, height - y_mid)),
        ("bottom-right", (x_mid, y_mid, width - x_mid, height - y_mid)),
    ]
    return [(name, rect) for name, rect in rects if rect[2] > 0 and rect[3] > 0]


def parse_region(spec: str, index: int, width: int, height: int) -> dict:
    """Parse `name=x,y,w,h` or `x,y,w,h` in comparison-canvas pixels."""
    raw = spec.strip()
    name = f"region-{index + 1}"
    coords = raw
    if "=" in raw:
        name, coords = raw.split("=", 1)
        name = name.strip()
        if not name:
            raise GateError("bad_region", f"Region {spec!r} has an empty name")
        if any(character.isspace() for character in name):
            raise GateError("bad_region", f"Region name {name!r} must not contain whitespace")
    parts = [part.strip() for part in coords.split(",")]
    if len(parts) != 4:
        raise GateError(
            "bad_region",
            f"Region {spec!r} must be `name=x,y,w,h` or `x,y,w,h` (four integers)",
        )
    try:
        x, y, w, h = (int(part) for part in parts)
    except ValueError:
        raise GateError("bad_region", f"Region {spec!r} coordinates must be integers")
    if w <= 0 or h <= 0:
        raise GateError("bad_region", f"Region {name!r} must have positive width and height")
    if x < 0 or y < 0 or x + w > width or y + h > height:
        raise GateError(
            "bad_region",
            f"Region {name!r} ({x},{y},{w},{h}) lies outside the {width}x{height} comparison canvas",
        )
    return {"name": name, "rect": [x, y, w, h]}


def crop(reference: np.ndarray, actual: np.ndarray, rect: list):
    x, y, w, h = rect
    return reference[y : y + h, x : x + w], actual[y : y + h, x : x + w]


# --------------------------------------------------------------------------- #
# Artifacts
# --------------------------------------------------------------------------- #


def heatmap_image(reference: np.ndarray, actual: np.ndarray, gain: float) -> Image.Image:
    diff = np.abs(reference.astype(np.float64) - actual.astype(np.float64))
    per_pixel = np.mean(diff, axis=2) if diff.ndim == 3 and diff.size else np.zeros(diff.shape[:2])
    heat = np.clip(per_pixel * gain, 0.0, 255.0) / 255.0
    positions = np.linspace(0.0, 1.0, len(HEATMAP_STOPS))
    channels = [
        np.interp(heat, positions, HEATMAP_STOPS[:, channel]) for channel in range(3)
    ]
    rgb = np.clip(np.rint(np.stack(channels, axis=-1)), 0, 255).astype(np.uint8)
    return Image.fromarray(rgb, mode="RGB")


def _font(size: int) -> ImageFont.ImageFont:
    try:
        return ImageFont.load_default(size=size)
    except Exception:
        return ImageFont.load_default()


def side_by_side_image(
    reference: Image.Image,
    actual: Image.Image,
    label_reference: str,
    label_actual: str,
) -> Image.Image:
    width, height = reference.size
    header = max(36, min(72, round(height * 0.034)))
    gap = max(4, round(width * 0.012))
    padding = max(8, round(header * 0.35))
    background = (15, 23, 42)
    foreground = (229, 231, 235)
    canvas = Image.new("RGB", (width * 2 + gap, height + header), background)
    canvas.paste(reference, (0, header))
    canvas.paste(actual, (width + gap, header))
    draw = ImageDraw.Draw(canvas)
    available = width - 2 * padding
    for text, x in ((label_reference, padding), (label_actual, width + gap + padding)):
        font_size = max(10, round(header * 0.46))
        font = _font(font_size)
        while font_size > 8 and draw.textlength(text, font=font) > available:
            font_size -= 1
            font = _font(font_size)
        draw.text((x, header / 2), text, fill=foreground, font=font, anchor="lm")
    return canvas


def write_json(path: Path, payload: dict) -> None:
    path.write_text(json.dumps(payload, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


# --------------------------------------------------------------------------- #
# CLI
# --------------------------------------------------------------------------- #


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="visual_gate.py",
        description="Compare a web reference PNG with a native render PNG and gate on documented thresholds.",
        epilog=(
            "Pass = every full-frame check and every --region check holds. Exit codes: "
            "0 pass, 1 gate failure or dimension mismatch, 2 usage/input error. "
            "Artifacts written to --out-dir: metrics.json, diff-heatmap.png, side-by-side.png."
        ),
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument("--reference", required=True, help="Reference PNG (for example mobile/reference/today/web.png)")
    parser.add_argument("--actual", required=True, help="Native render PNG to compare against the reference")
    parser.add_argument("--out-dir", required=True, help="Directory for metrics.json, diff-heatmap.png and side-by-side.png")
    parser.add_argument("--width", type=int, default=None, help="Comparison canvas width in pixels; requires --height")
    parser.add_argument("--height", type=int, default=None, help="Comparison canvas height in pixels; requires --width")
    parser.add_argument("--mae-max", type=float, default=DEFAULT_MAE_MAX, help=f"Fail when MAE exceeds this (default {DEFAULT_MAE_MAX})")
    parser.add_argument("--rmse-max", type=float, default=DEFAULT_RMSE_MAX, help=f"Fail when RMSE exceeds this (default {DEFAULT_RMSE_MAX})")
    parser.add_argument("--ssim-min", type=float, default=DEFAULT_SSIM_MIN, help=f"Fail when SSIM is below this (default {DEFAULT_SSIM_MIN})")
    parser.add_argument("--within-min", type=float, default=DEFAULT_WITHIN_MIN, help=f"Fail when withinTolerance is below this (default {DEFAULT_WITHIN_MIN})")
    parser.add_argument("--tolerance", type=int, default=DEFAULT_TOLERANCE, help=f"Per-pixel tolerance out of 255 for withinTolerance (default {DEFAULT_TOLERANCE})")
    parser.add_argument("--region", action="append", default=[], metavar="[NAME=]X,Y,W,H", help="Extra rectangle (comparison-canvas pixels) that must also pass; repeatable")
    parser.add_argument("--heatmap-gain", type=float, default=DEFAULT_HEATMAP_GAIN, help=f"Difference amplification for the heatmap (default {DEFAULT_HEATMAP_GAIN})")
    parser.add_argument("--content-mae-max", type=float, default=DEFAULT_CONTENT_MAE_MAX, help=f"Fail when foreground/content MAE exceeds this (default {DEFAULT_CONTENT_MAE_MAX})")
    parser.add_argument("--content-within-min", type=float, default=DEFAULT_CONTENT_WITHIN_MIN, help=f"Fail when foreground/content withinTolerance is below this (default {DEFAULT_CONTENT_WITHIN_MIN})")
    parser.add_argument("--content-threshold", type=int, default=DEFAULT_CONTENT_THRESHOLD, help=f"Per-channel distance from the dominant background that marks a foreground pixel (default {DEFAULT_CONTENT_THRESHOLD})")
    parser.add_argument("--align-max-shift", type=int, default=DEFAULT_ALIGN_MAX_SHIFT, help=f"Fail when the best whole-image alignment shift exceeds this many comparison pixels; -1 disables (default {DEFAULT_ALIGN_MAX_SHIFT})")
    parser.add_argument("--label-reference", default=None, help="Header label for the reference panel (default: REFERENCE · <file>")
    parser.add_argument("--label-actual", default=None, help="Header label for the actual panel (default: ACTUAL · <file>)")
    return parser


def validate_args(args) -> None:
    if (args.width is None) != (args.height is None):
        raise GateError("bad_argument", "--width and --height must be given together")
    if args.width is not None and (args.width <= 0 or args.height <= 0):
        raise GateError("bad_argument", "--width and --height must be positive integers")
    if not math.isfinite(args.mae_max) or args.mae_max < 0:
        raise GateError("bad_argument", "--mae-max must be a finite number >= 0")
    if not math.isfinite(args.rmse_max) or args.rmse_max < 0:
        raise GateError("bad_argument", "--rmse-max must be a finite number >= 0")
    if not math.isfinite(args.ssim_min) or not (-1.0 <= args.ssim_min <= 1.0):
        raise GateError("bad_argument", "--ssim-min must be between -1 and 1")
    if not math.isfinite(args.within_min) or not (0.0 <= args.within_min <= 1.0):
        raise GateError("bad_argument", "--within-min must be between 0 and 1")
    if not (0 <= args.tolerance <= 255):
        raise GateError("bad_argument", "--tolerance must be an integer between 0 and 255")
    if not math.isfinite(args.heatmap_gain) or args.heatmap_gain <= 0:
        raise GateError("bad_argument", "--heatmap-gain must be a finite number > 0")
    if not math.isfinite(args.content_mae_max) or not (0.0 <= args.content_mae_max <= 255.0):
        raise GateError("bad_argument", "--content-mae-max must be between 0 and 255")
    if not math.isfinite(args.content_within_min) or not (0.0 <= args.content_within_min <= 1.0):
        raise GateError("bad_argument", "--content-within-min must be between 0 and 1")
    if not (0 <= args.content_threshold <= 254):
        raise GateError("bad_argument", "--content-threshold must be an integer between 0 and 254")
    if args.align_max_shift < -1:
        raise GateError("bad_argument", "--align-max-shift must be >= 0, or -1 to disable alignment gating")


def thresholds_from_args(args) -> dict:
    return {
        "maeMax": args.mae_max,
        "rmseMax": args.rmse_max,
        "ssimMin": args.ssim_min,
        "withinMin": args.within_min,
        "tolerance": args.tolerance,
        "regionsGated": True,
        "quadrantsGated": False,
        "contentMaeMax": args.content_mae_max,
        "contentWithinMin": args.content_within_min,
        "contentThreshold": args.content_threshold,
        "alignMaxShift": args.align_max_shift,
        "alignGated": args.align_max_shift >= 0,
        "toleranceOutOf": 255,
    }


def prepare_out_dir(out_dir: str) -> Path:
    path = Path(out_dir)
    try:
        path.mkdir(parents=True, exist_ok=True)
    except OSError as error:
        raise GateError("out_dir_failed", f"Cannot create output directory {out_dir}: {error}")
    if not path.is_dir():
        raise GateError("out_dir_failed", f"Output path is not a directory: {out_dir}")
    # Drop only the artifacts this tool owns, so a failed rerun cannot leave stale
    # heatmaps next to a fresh metrics.json.
    for name in (ARTIFACT_METRICS, ARTIFACT_HEATMAP, ARTIFACT_SIDE_BY_SIDE):
        try:
            (path / name).unlink(missing_ok=True)
        except OSError:
            pass
    return path


def error_report(code: str, message: str, args=None) -> dict:
    report = {
        "tool": TOOL,
        "version": VERSION,
        "ok": False,
        "verdict": "error",
        "error": {"code": code, "message": message},
    }
    if args is not None:
        report["reference"] = {"path": args.reference}
        report["actual"] = {"path": args.actual}
        report["outDir"] = args.out_dir
    return report


def dimension_mismatch_report(args, reference_info: dict, actual_info: dict, expected: tuple) -> dict:
    actual_size = [actual_info["width"], actual_info["height"]]
    expected_size = [expected[0], expected[1]]
    message = (
        f"Dimension mismatch: actual is {actual_size[0]}x{actual_size[1]}, "
        f"expected {expected_size[0]}x{expected_size[1]} (reference native size "
        f"{reference_info['width']}x{reference_info['height']})."
    )
    if args.width is not None:
        message += " The reference is resized to --width/--height; the actual PNG must already be that size."
    else:
        message += " Pass --width/--height to compare at a different size."
    return {
        "tool": TOOL,
        "version": VERSION,
        "ok": False,
        "verdict": "fail",
        "error": {"code": "dimension_mismatch", "message": message},
        "reference": reference_info,
        "actual": actual_info,
        "dimensions": {
            "reference": [reference_info["width"], reference_info["height"]],
            "actual": actual_size,
            "expected": expected_size,
            "comparison": expected_size,
            "match": False,
            "referenceResized": False,
        },
        "thresholds": thresholds_from_args(args),
        "metrics": None,
        "checks": [],
        "failures": ["dimension_mismatch"],
        "quadrants": [],
        "regions": [],
        "artifacts": {"metrics": ARTIFACT_METRICS, "diffHeatmap": None, "sideBySide": None},
        "ssimMethod": SSIM_METHOD,
        "outDir": args.out_dir,
    }


def run(args) -> tuple:
    validate_args(args)
    reference_arr, reference_info = load_png(args.reference)
    actual_arr, actual_info = load_png(args.actual)

    reference_native = (reference_info["width"], reference_info["height"])
    actual_native = (actual_info["width"], actual_info["height"])
    if args.width is not None:
        expected = (args.width, args.height)
    else:
        expected = reference_native

    # Regions are always in comparison-canvas space; validate before any comparison.
    regions = [
        parse_region(spec, index, expected[0], expected[1])
        for index, spec in enumerate(args.region)
    ]
    names = [region["name"] for region in regions]
    if len(names) != len(set(names)):
        raise GateError("bad_region", f"Region names must be unique; got {names}")

    out_path = prepare_out_dir(args.out_dir)

    if actual_native != expected:
        report = dimension_mismatch_report(args, reference_info, actual_info, expected)
        write_json(out_path / ARTIFACT_METRICS, report)
        return report, 1

    reference_resized = reference_native != expected
    if reference_resized:
        reference_img = Image.fromarray(reference_arr, mode="RGB").resize(expected, Image.Resampling.LANCZOS)
        reference_arr = np.asarray(reference_img, dtype=np.uint8).copy()
    else:
        reference_img = Image.fromarray(reference_arr, mode="RGB")
    actual_img = Image.fromarray(actual_arr, mode="RGB")

    thresholds = thresholds_from_args(args)

    metrics = error_metrics(reference_arr, actual_arr, args.tolerance)
    checks = threshold_checks("global", metrics, thresholds)
    background = estimate_background(reference_arr)
    content = content_metrics(
        reference_arr, actual_arr, background, args.content_threshold, args.tolerance
    )
    alignment = alignment_estimate(reference_arr, actual_arr, args.align_max_shift)
    checks.extend(content_threshold_checks(content, thresholds))
    checks.extend(alignment_threshold_checks(alignment))
    failures = [describe_failure(check) for check in checks if not check["ok"]]

    quadrants = []
    for name, rect in quadrant_rects(expected[0], expected[1]):
        ref_crop, act_crop = crop(reference_arr, actual_arr, rect)
        quadrants.append(
            {
                "name": name,
                "rect": list(rect),
                "metrics": error_metrics(ref_crop, act_crop, args.tolerance),
            }
        )

    region_reports = []
    for region in regions:
        ref_crop, act_crop = crop(reference_arr, actual_arr, region["rect"])
        region_metrics = error_metrics(ref_crop, act_crop, args.tolerance)
        region_checks = threshold_checks(region["name"], region_metrics, thresholds)
        region_failures = [describe_failure(check) for check in region_checks if not check["ok"]]
        checks.extend(region_checks)
        failures.extend(region_failures)
        region_reports.append(
            {
                "name": region["name"],
                "rect": region["rect"],
                "ok": not region_failures,
                "metrics": region_metrics,
                "checks": region_checks,
                "failures": region_failures,
            }
        )

    ok = not failures
    report = {
        "tool": TOOL,
        "version": VERSION,
        "ok": ok,
        "verdict": "pass" if ok else "fail",
        "dimensions": {
            "reference": list(reference_native),
            "actual": list(actual_native),
            "expected": list(expected),
            "comparison": list(expected),
            "match": True,
            "referenceResized": reference_resized,
        },
        "reference": reference_info,
        "actual": actual_info,
        "alphaCompositing": "alpha channels are composited over white before comparison",
        "thresholds": thresholds,
        "metrics": metrics,
        "content": content,
        "alignment": alignment,
        "checks": checks,
        "failures": failures,
        "quadrants": quadrants,
        "regions": region_reports,
        "ssimMethod": SSIM_METHOD,
        "heatmap": {
            "gain": args.heatmap_gain,
            "scale": "per-pixel mean |RGB delta| x gain clamped to 0..255, magma-like ramp",
        },
        "artifacts": {
            "metrics": ARTIFACT_METRICS,
            "diffHeatmap": ARTIFACT_HEATMAP,
            "sideBySide": ARTIFACT_SIDE_BY_SIDE,
        },
        "outDir": args.out_dir,
    }

    heatmap = heatmap_image(reference_arr, actual_arr, args.heatmap_gain)
    heatmap.save(out_path / ARTIFACT_HEATMAP, format="PNG", optimize=True)

    label_reference = args.label_reference or f"REFERENCE · {Path(args.reference).name}"
    label_actual = args.label_actual or f"ACTUAL · {Path(args.actual).name}"
    side = side_by_side_image(reference_img, actual_img, label_reference, label_actual)
    side.save(out_path / ARTIFACT_SIDE_BY_SIDE, format="PNG", optimize=True)

    write_json(out_path / ARTIFACT_METRICS, report)
    return report, 0 if ok else 1


def main(argv=None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    try:
        report, code = run(args)
    except GateError as error:
        report = error_report(error.code, error.message, args)
        try:
            out_path = prepare_out_dir(args.out_dir)
            write_json(out_path / ARTIFACT_METRICS, report)
        except Exception:
            pass
        print(json.dumps(report, indent=2, ensure_ascii=False))
        print(f"visual_gate: {error.code}: {error.message}", file=sys.stderr)
        return error.exit_code
    except Exception as error:  # unexpected: keep stdout valid JSON, exit 2
        report = error_report("internal_error", f"{type(error).__name__}: {error}", args)
        print(json.dumps(report, indent=2, ensure_ascii=False))
        print(f"visual_gate: internal_error: {type(error).__name__}: {error}", file=sys.stderr)
        return 2
    print(json.dumps(report, indent=2, ensure_ascii=False))
    return code


if __name__ == "__main__":
    sys.exit(main())
