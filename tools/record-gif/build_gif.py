#!/usr/bin/env python3
"""Turn the deterministic demo capture into the README GIF.

Pipeline:
  1. `cargo run --release --features demo-recorder --bin record-demo -- target/demo-frames`
  2. `python tools/record-gif/build_gif.py`

The Rust recorder writes the real `ui::render` cell frames (100x21 cells) and a
tiny manifest of beat markers. This script rasterizes those cells at 10x20 px
per cell (1000x420), draws the in-scene chapter ribbons and outro card, and
pipes the frames to ffmpeg for a 25 fps looping GIF.
"""

from __future__ import annotations

import argparse
import json
import math
import shutil
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from fontTools.ttLib import TTFont
from PIL import Image, ImageDraw, ImageFilter, ImageFont

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
FONT_DIR = HERE / "fonts"
DEFAULT_FRAMES = ROOT / "target" / "demo-frames"
DEFAULT_OUT = ROOT / "assets" / "hatchwick.gif"
DEFAULT_PREVIEW = ROOT / "target" / "demo-preview"

# ── Palette (shared with the game's pastel UI) ─────────────────────────────
INK = (0x4A, 0x3B, 0x5C)
MUTED = (0x7A, 0x6A, 0x91)
PAPER = (0xFF, 0xF8, 0xEB)
CREAM = (0xFF, 0xF4, 0xE6)
NIGHT_BG = (0x2B, 0x2E, 0x68)
NIGHT_TEXT = (0xD8, 0xD0, 0xFF)
PLUM_VEIL = (0x24, 0x1B, 0x38)

PEACH = (0xFF, 0xC4, 0x98)
PINK = (0xFF, 0x9E, 0xC4)
LAVENDER = (0xB8, 0xA7, 0xFF)
TEAL = (0x6E, 0xD2, 0xC0)
GOLD = (0xFF, 0xD8, 0x6B)
AMBER = (0xF5, 0xB9, 0x42)
GREEN = (0x74, 0xC9, 0x9B)
BLUE = (0x7A, 0xA2, 0xE8)
STAGE_GEMS = [PEACH, PINK, LAVENDER, TEAL, GOLD, GREEN, BLUE]
FORM_FLASH = (1.0, 0.66, 0.36, 0.14)  # four-frame soft flash when adult forms swap


def mix(a: tuple[int, int, int], b: tuple[int, int, int], t: float) -> tuple[int, int, int]:
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))  # type: ignore[return-value]


def load_var(name: str, size: float, weight: float | None = None) -> ImageFont.FreeTypeFont:
    font = ImageFont.truetype(str(FONT_DIR / name), round(size))
    if weight is not None:
        try:
            font.set_variation_by_axes([weight])
        except OSError:
            pass
    return font


def load_static(name: str, size: float) -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(str(FONT_DIR / name), round(size))


PIXEL_FONT = "PixelifySans.ttf"
MONO_FONT = "JetBrainsMono.ttf"
SYM2_FONT = "NotoSansSymbols2.ttf"
SYM_FONT = "NotoSansSymbols.ttf"


# ── TUI cell rasterizer ────────────────────────────────────────────────────
class CellRenderer:
    """Rasterize the game's 100x21 cell grid at 10x20 px per cell.

    Half-block cells (`▀`) are drawn as exact rectangles, so the pixel scene is
    lossless. Everything else uses JetBrains Mono with symbol fallbacks.
    """

    SS = 2

    def __init__(self, cw: int, ch: int):
        self.cw = cw
        self.ch = ch
        self._cmap = {
            "mono": set(TTFont(FONT_DIR / MONO_FONT).getBestCmap()),
            "sym2": set(TTFont(FONT_DIR / SYM2_FONT).getBestCmap()),
            "sym": set(TTFont(FONT_DIR / SYM_FONT).getBestCmap()),
        }
        ss = self.SS
        self._fonts = {
            ("mono", False): load_var(MONO_FONT, 14 * ss, 450),
            ("mono", True): load_var(MONO_FONT, 14 * ss, 760),
            # Symbol fonts need a larger optical size to sit beside 14px mono.
            ("sym2", False): load_var(SYM2_FONT, 17 * ss, 520),
            ("sym2", True): load_var(SYM2_FONT, 17 * ss, 620),
            ("sym", False): load_var(SYM_FONT, 19 * ss, 520),
            ("sym", True): load_var(SYM_FONT, 19 * ss, 600),
        }
        self._masks: dict[tuple[str, bool], Image.Image] = {}
        self._offsets = {
            "mono": (0, 0),
            "sym2": (0, -0.5),
            "sym": (0, 0),
        }
        # A few small glyphs read better when given a little extra optical size.
        self._scales = {
            "★": 1.06,
            "✿": 1.08,
            "☀": 1.24,
            "☾": 1.12,
            "♪": 1.34,
        }
        # Custom-drawn masks keep the HUD crisp: font glyphs for these tiny
        # shapes lose their thin strokes at 10x20 px.
        self._custom = set("●○♥♡✦")

    def _family(self, ch: str) -> str:
        cp = ord(ch)
        if cp in self._cmap["mono"]:
            return "mono"
        if cp in self._cmap["sym2"]:
            return "sym2"
        if cp in self._cmap["sym"]:
            return "sym"
        raise ValueError(f"no bundled font has a glyph for U+{cp:04X} {ch!r}")

    def _font_for(self, ch: str, bold: bool) -> ImageFont.FreeTypeFont:
        family = self._family(ch)
        scale = self._scales.get(ch, 1.0)
        if scale == 1.0:
            return self._fonts[(family, bold)]
        base_size = {"mono": 14.0, "sym2": 17.0, "sym": 19.0}[family]
        weight = {
            "mono": 760 if bold else 450,
            "sym2": 620 if bold else 520,
            "sym": 600 if bold else 520,
        }[family]
        key = (family, bold, round(base_size * scale * self.SS))
        if key not in self._fonts:
            filename = {"mono": MONO_FONT, "sym2": SYM2_FONT, "sym": SYM_FONT}[family]
            self._fonts[key] = load_var(filename, base_size * scale * self.SS, weight)  # type: ignore[index]
        return self._fonts[key]  # type: ignore[index]

    def _custom_mask(self, ch: str) -> Image.Image:
        ss = 4
        w, h = self.cw * ss, self.ch * ss
        tile = Image.new("L", (w, h), 0)
        d = ImageDraw.Draw(tile)
        cx, cy = w / 2, h / 2
        if ch in "●○":
            r = 3.05 * ss
            box = (cx - r, cy - r, cx + r, cy + r)
            if ch == "●":
                d.ellipse(box, fill=255)
            else:
                # 1.35px ring: readable and visually matched to the filled pip.
                d.ellipse(box, outline=255, width=round(1.35 * ss))
        elif ch in "♥♡":
            scale = 0.29 * ss

            def heart(radius_scale: float, dy: float) -> list[tuple[float, float]]:
                points = []
                for step in range(96):
                    t = 2.0 * math.pi * step / 96
                    x = 16.0 * math.sin(t) ** 3
                    y = -(13.0 * math.cos(t) - 5.0 * math.cos(2 * t) - 2.0 * math.cos(3 * t) - math.cos(4 * t))
                    points.append((cx + x * scale * radius_scale, cy + y * scale * radius_scale + dy * ss))
                return points

            d.polygon(heart(1.0, 0.55), fill=255)
            if ch == "♡":
                d.polygon(heart(0.58, 0.75), fill=0)
        elif ch == "✦":
            r = 4.4 * ss
            k = r * 0.27
            d.polygon(
                [
                    (cx, cy - r),
                    (cx + k, cy - k),
                    (cx + r, cy),
                    (cx + k, cy + k),
                    (cx, cy + r),
                    (cx - k, cy + k),
                    (cx - r, cy),
                    (cx - k, cy - k),
                ],
                fill=255,
            )
        return tile.resize((self.cw, self.ch), Image.Resampling.LANCZOS)

    def mask(self, ch: str, bold: bool) -> Image.Image:
        key = (ch, bold)
        if key in self._masks:
            return self._masks[key]
        if ch in self._custom:
            tile = self._custom_mask(ch)
        else:
            family = self._family(ch)
            font = self._font_for(ch, bold)
            ss = self.SS
            tile = Image.new("L", (self.cw * ss, self.ch * ss), 0)
            draw = ImageDraw.Draw(tile)
            ox, oy = self._offsets[family]
            draw.text(
                (self.cw * ss / 2 + ox * ss, self.ch * ss / 2 + oy * ss),
                ch,
                font=font,
                fill=255,
                anchor="mm",
            )
            tile = tile.resize((self.cw, self.ch), Image.Resampling.LANCZOS)
        self._masks[key] = tile
        return tile

    def render(self, frame: np.ndarray, cols: int, rows: int) -> Image.Image:
        cw, ch = self.cw, self.ch
        chs = frame["ch"].astype(np.uint32)
        fg = frame["fg"].astype(np.uint32)
        bg = frame["bg"].astype(np.uint32)

        # The speech-bubble tail is painted with `Canvas::put`, i.e. a Reset
        # background. A terminal shows the sky behind it; copy the neighbor
        # scene cell so the tail blends in instead of sitting on a black box.
        reset = bg == 0
        if reset.any():
            ys, xs = np.nonzero(reset)
            bg = bg.copy()
            fg = fg.copy()
            for y, x in zip(ys.tolist(), xs.tolist()):
                src = x - 1 if x > 0 else x + 1
                bg[y, x] = bg[y, src]
                fg[y, x] = bg[y, src]

        def rgb(vals: np.ndarray) -> np.ndarray:
            out = np.empty((*vals.shape, 3), dtype=np.uint8)
            out[..., 0] = (vals >> 16) & 0xFF
            out[..., 1] = (vals >> 8) & 0xFF
            out[..., 2] = vals & 0xFF
            return out

        fg_rgb = rgb(fg)
        bg_rgb = rgb(bg)
        half = chs == 0x2580  # '▀'
        top_cells = np.where(half[..., None], fg_rgb, bg_rgb)
        hh = ch // 2
        top = np.repeat(np.repeat(top_cells, hh, axis=0), cw, axis=1)
        top = top.reshape(rows, hh, cols * cw, 3)
        bot = np.repeat(np.repeat(bg_rgb, hh, axis=0), cw, axis=1)
        bot = bot.reshape(rows, hh, cols * cw, 3)
        pixels = np.stack([top, bot], axis=1).reshape(rows * ch, cols * cw, 3)
        image = Image.fromarray(pixels, "RGB")
        draw_paste = image.paste
        for y in range(rows):
            row_ch = chs[y]
            row_bold = frame["bold"][y]
            for x in range(cols):
                cp = int(row_ch[x])
                if cp == 32 or cp == 0x2580:
                    continue
                c = chr(cp)
                m = self.mask(c, bool(row_bold[x]))
                r, g, b = (int(v) for v in fg_rgb[y, x])
                draw_paste((r, g, b), (x * cw, y * ch), m)
        return image


# ── Overlay drawing helpers ────────────────────────────────────────────────
def tracked_width(font: ImageFont.FreeTypeFont, text: str, tracking: float) -> float:
    return sum(font.getlength(c) for c in text) + tracking * max(0, len(text) - 1)


def draw_tracked(
    draw: ImageDraw.ImageDraw,
    x: float,
    y: float,
    text: str,
    font: ImageFont.FreeTypeFont,
    fill: tuple[int, ...],
    tracking: float,
) -> float:
    for c in text:
        draw.text((x, y), c, font=font, fill=fill, anchor="lm")
        x += font.getlength(c) + tracking
    return x


def draw_centered_tracked(
    draw: ImageDraw.ImageDraw,
    cx: float,
    y: float,
    text: str,
    font: ImageFont.FreeTypeFont,
    fill: tuple[int, ...],
    tracking: float,
) -> None:
    width = tracked_width(font, text, tracking)
    draw_tracked(draw, cx - width / 2, y, text, font, fill, tracking)


def draw_sparkle(
    draw: ImageDraw.ImageDraw,
    cx: float,
    cy: float,
    radius: float,
    color: tuple[int, ...],
) -> None:
    """A four-point pastel star with a plump center."""
    k = radius * 0.26
    points = [
        (cx, cy - radius),
        (cx + k, cy - k),
        (cx + radius, cy),
        (cx + k, cy + k),
        (cx, cy + radius),
        (cx - k, cy + k),
        (cx - radius, cy),
        (cx - k, cy - k),
    ]
    draw.polygon(points, fill=color)


@dataclass(frozen=True)
class RibbonSpec:
    title: str
    detail: str
    accent: tuple[int, int, int]
    dark: bool = False


@dataclass
class RibbonArt:
    image: Image.Image
    pad: int


def render_ribbon(spec: RibbonSpec) -> RibbonArt:
    """Pre-render a paper chapter pill at 2x, then downsample for crisp edges."""
    S = 2
    title_font = load_var(PIXEL_FONT, 22 * S, 700)
    detail_font = load_var(MONO_FONT, 10 * S, 660)
    detail = spec.detail.upper()
    track = 0.45 * S
    title_w = title_font.getlength(spec.title)
    detail_w = tracked_width(detail_font, detail, track)
    text_w = max(title_w, detail_w)

    pad_l, pad_r = 13 * S, 16 * S
    dot, dot_gap = 12 * S, 9 * S
    pill_w = int(math.ceil(pad_l + dot + dot_gap + text_w + pad_r))
    if pill_w % 2:
        pill_w += 1
    pill_h = 46 * S
    margin = 14 * S
    W, H = pill_w + margin * 2, pill_h + margin * 2

    canvas = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    shadow = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    sd = ImageDraw.Draw(shadow)
    sd.rounded_rectangle(
        (margin, margin + 4 * S, margin + pill_w, margin + pill_h + 4 * S),
        radius=13 * S,
        fill=(*PLUM_VEIL, 115),
    )
    canvas = Image.alpha_composite(canvas, shadow.filter(ImageFilter.GaussianBlur(3.2 * S)))
    d = ImageDraw.Draw(canvas)
    x0, y0 = margin, margin
    x1, y1 = x0 + pill_w, y0 + pill_h
    bg = NIGHT_BG if spec.dark else PAPER
    border = spec.accent if spec.dark else mix(spec.accent, INK, 0.16)
    title_col = CREAM if spec.dark else INK
    detail_col = NIGHT_TEXT if spec.dark else (0x68, 0x58, 0x82)
    d.rounded_rectangle((x0, y0, x1, y1), radius=13 * S, fill=bg)
    d.rounded_rectangle((x0, y0, x1, y1), radius=13 * S, outline=border, width=2 * S)

    # Tiny pastel "gem" marker matching the stage color.
    gx0 = x0 + pad_l
    gy0 = y0 + (pill_h - dot) // 2
    d.rounded_rectangle(
        (gx0, gy0, gx0 + dot, gy0 + dot),
        radius=4 * S,
        fill=spec.accent,
        outline=mix(spec.accent, INK, 0.28),
        width=max(1, S),
    )
    d.rounded_rectangle(
        (gx0 + 2 * S, gy0 + 2 * S, gx0 + 5 * S, gy0 + 5 * S),
        radius=S,
        fill=mix(spec.accent, (255, 255, 255), 0.55),
    )

    tx = gx0 + dot + dot_gap
    # Optical vertical centers for the pixel display face + tiny mono detail.
    d.text((tx, y0 + pill_h * 0.335), spec.title, font=title_font, fill=title_col, anchor="lm")
    draw_tracked(d, tx, y0 + pill_h * 0.705, detail, detail_font, detail_col, track)

    final = canvas.resize((W // S, H // S), Image.Resampling.LANCZOS)
    return RibbonArt(final, margin // S)


@dataclass
class OutroArt:
    image: Image.Image
    pad: int
    width: int
    height: int


def render_outro_card() -> OutroArt:
    S = 2
    card_w, card_h = 600, 200
    pad = 26
    W, H = (card_w + 2 * pad) * S, (card_h + 2 * pad) * S
    canvas = Image.new("RGBA", (W, H), (0, 0, 0, 0))

    # Soft plum shadow.
    shadow = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    sd = ImageDraw.Draw(shadow)
    sd.rounded_rectangle(
        (pad * S, (pad + 7) * S, (pad + card_w) * S, (pad + card_h + 7) * S),
        radius=24 * S,
        fill=(*PLUM_VEIL, 150),
    )
    canvas = Image.alpha_composite(canvas, shadow.filter(ImageFilter.GaussianBlur(9 * S)))

    # Paper card with a barely-there warm gradient.
    x0, y0 = pad * S, pad * S
    x1, y1 = x0 + card_w * S, y0 + card_h * S
    grad = np.zeros((card_h * S, card_w * S, 4), dtype=np.uint8)
    top, bottom = (0xFF, 0xF9, 0xED), (0xFF, 0xEF, 0xF5)
    for yy in range(card_h * S):
        t = yy / max(1, card_h * S - 1)
        grad[yy, :, :3] = mix(top, bottom, t)
        grad[yy, :, 3] = 255
    grad_img = Image.fromarray(grad, "RGBA")
    mask = Image.new("L", (card_w * S, card_h * S), 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        (0, 0, card_w * S - 1, card_h * S - 1), radius=24 * S, fill=255
    )
    canvas.paste(grad_img, (x0, y0), mask)

    d = ImageDraw.Draw(canvas)
    d.rounded_rectangle((x0, y0, x1, y1), radius=24 * S, outline=PINK, width=2 * S)
    # Soft inner hairline for a paper-edge feel.
    inset = 5 * S
    d.rounded_rectangle(
        (x0 + inset, y0 + inset, x1 - inset, y1 - inset),
        radius=20 * S,
        outline=(255, 255, 255, 120),
        width=S,
    )

    cx = W / 2

    # Seven pastel gems: one for each shape in the parade.
    gem, gap = 8 * S, 9 * S
    total = len(STAGE_GEMS) * gem + (len(STAGE_GEMS) - 1) * gap
    gx = cx - total / 2
    gy = y0 + 20 * S
    for color in STAGE_GEMS:
        d.rounded_rectangle(
            (gx, gy, gx + gem, gy + gem),
            radius=2.5 * S,
            fill=color,
            outline=mix(color, INK, 0.18),
            width=S,
        )
        gx += gem + gap

    # Wordmark with two hand-drawn sparkles.
    word_font = load_var(PIXEL_FONT, 56 * S, 700)
    word = "Hatchwick"
    word_w = word_font.getlength(word)
    word_cy = y0 + 67 * S
    d.text((cx, word_cy), word, font=word_font, fill=INK, anchor="mm")
    draw_sparkle(d, cx - word_w / 2 - 27 * S, word_cy - 3 * S, 11 * S, GOLD)
    draw_sparkle(d, cx + word_w / 2 + 25 * S, word_cy + 2 * S, 8 * S, PINK)
    draw_sparkle(d, cx + word_w / 2 + 38 * S, word_cy - 11 * S, 4.5 * S, LAVENDER)

    tag_font = load_var(MONO_FONT, 15 * S, 560)
    draw_centered_tracked(
        d,
        cx,
        y0 + 106 * S,
        "A cozy pixel friend for your terminal.",
        tag_font,
        (0x5D, 0x4B, 0x73),
        0.2 * S,
    )

    # Call-to-action pill.
    cta_font = load_var(MONO_FONT, 13.5 * S, 720)
    cta = "github.com/KakiGit/Hatchwick"
    cta_track = 0.15 * S
    cta_w = tracked_width(cta_font, cta, cta_track)
    btn_h = 36 * S
    btn_w = cta_w + 46 * S
    bx0 = cx - btn_w / 2
    by0 = y0 + 132 * S
    d.rounded_rectangle(
        (bx0, by0, bx0 + btn_w, by0 + btn_h),
        radius=12 * S,
        fill=INK,
    )
    draw_sparkle(d, bx0 + 18 * S, by0 + btn_h / 2, 6 * S, GOLD)
    draw_tracked(
        d,
        bx0 + 31 * S,
        by0 + btn_h / 2 - 0.5 * S,
        cta,
        cta_font,
        CREAM,
        cta_track,
    )

    final = canvas.resize((W // S, H // S), Image.Resampling.LANCZOS)
    return OutroArt(final, pad, card_w, card_h)


# ── Timeline / ribbon schedule ─────────────────────────────────────────────
@dataclass
class TimedRibbon:
    start: int
    end: int  # exclusive
    spec: RibbonSpec
    art: RibbonArt

    @property
    def length(self) -> int:
        return self.end - self.start


def ease_out_cubic(p: float) -> float:
    p = min(1.0, max(0.0, p))
    return 1.0 - (1.0 - p) ** 3


def build_schedule(marks: dict[str, int], frames: int, fps: int) -> list[TimedRibbon]:
    sec = lambda s: round(s * fps)  # noqa: E731
    start, hatch, child, teen = marks["start"], marks["hatch"], marks["child"], marks["teen"]
    play, play_done, adult = marks["play"], marks["play_done"], marks["adult"]
    spark, dewdrop, pebble = marks["form_spark"], marks["form_dewdrop"], marks["form_pebble"]
    elder, night, sunrise = marks["elder"], marks["night"], marks["sunrise"]
    outro = marks["outro"]

    raw: list[tuple[int, int, RibbonSpec]] = [
        (
            start,
            start + sec(1.08),
            RibbonSpec("Hatchwick", "A cozy pixel friend for your terminal", GOLD),
        ),
        (start + sec(1.12), hatch, RibbonSpec("Egg", "1 min · stage 1 of 6", PEACH)),
        (hatch, hatch + sec(1.75), RibbonSpec("Baby", "10 min · stage 2 of 6", PINK)),
        (child, child + sec(1.70), RibbonSpec("Child", "1 hr · stage 3 of 6", LAVENDER)),
        (teen, play, RibbonSpec("Teen", "4 hrs · stage 4 of 6", TEAL)),
        (play, play_done + sec(0.28), RibbonSpec("Play time", "Catch the Stars!", GOLD)),
        (adult, spark, RibbonSpec("Adult", "24 hrs · 3 adult forms", GOLD)),
        (spark, dewdrop, RibbonSpec("Spark", "Adult form · 1 of 3", AMBER)),
        (dewdrop, pebble, RibbonSpec("Dewdrop", "Adult form · 2 of 3", GREEN)),
        (pebble, min(pebble + sec(1.25), elder), RibbonSpec("Pebble", "Adult form · 3 of 3", BLUE)),
        (elder, elder + sec(1.52), RibbonSpec("Elder", "48 hrs · stage 6 of 6", GOLD)),
        (
            night + sec(0.32),
            sunrise - sec(0.08),
            RibbonSpec("Sweet dreams", "Night · time to rest", LAVENDER, dark=True),
        ),
        (
            sunrise,
            outro,
            RibbonSpec("Good morning", "Rise and shine, Mochi!", PEACH),
        ),
    ]

    # Clip neighbors so only one ribbon is ever on screen, then drop fragments
    # too short to animate cleanly.
    raw.sort(key=lambda item: item[0])
    timed: list[TimedRibbon] = []
    for i, (a, b, spec) in enumerate(raw):
        a = max(start, a)
        b = min(frames, b)
        if i + 1 < len(raw):
            b = min(b, raw[i + 1][0])
        if b - a < sec(0.32):
            continue
        timed.append(TimedRibbon(a, b, spec, render_ribbon(spec)))
    return timed


# ── Frame composition ──────────────────────────────────────────────────────
class Compositor:
    def __init__(
        self,
        frames: np.ndarray,
        marks: dict[str, int],
        fps: int,
        cols: int,
        rows: int,
        cell_w: int,
        cell_h: int,
    ):
        self.frames = frames
        self.fps = fps
        self.cols, self.rows = cols, rows
        self.width, self.height = cols * cell_w, rows * cell_h
        self.marks = marks
        self.total = len(frames)
        self.cells = CellRenderer(cell_w, cell_h)
        self.schedule = build_schedule(marks, self.total, fps)
        self.outro_art = render_outro_card()
        # Cache of TUI frames; every frame is composited once per pass.
        self._last_index: int | None = None
        self._last_tui: Image.Image | None = None

    def base(self, index: int) -> Image.Image:
        if self._last_index == index and self._last_tui is not None:
            return self._last_tui.copy()
        tui = self.cells.render(self.frames[index], self.cols, self.rows)
        self._last_index = index
        self._last_tui = tui
        return tui.copy()

    def compose(self, index: int) -> Image.Image:
        image = self.base(index).convert("RGBA")

        # A tiny pastel flash softens the instant sprite swap between the three
        # adult forms (they share one stage, so the game swaps art directly).
        for name, strength in (("form_spark", 0.26), ("form_dewdrop", 0.30), ("form_pebble", 0.30)):
            mark = self.marks.get(name)
            if mark is None:
                continue
            age = index - mark
            if 0 <= age < len(FORM_FLASH):
                alpha = round(255 * strength * FORM_FLASH[age])
                if alpha > 0:
                    image = Image.alpha_composite(
                        image, Image.new("RGBA", image.size, (255, 252, 246, alpha))
                    )

        # Outro veil + card sit above the game, below nothing else.
        outro_start = self.marks["outro"]
        end = self.marks.get("end", self.total)
        if outro_start <= index < end:
            length = end - outro_start
            local = index - outro_start
            fade_in = max(1, round(self.fps * 0.30))
            fade_out = max(1, round(self.fps * 0.28))
            if local < fade_in:
                a = ease_out_cubic((local + 1) / fade_in)
                appear = a
            elif local >= length - 1 - fade_out:
                # Fade all the way to zero on the final frame for a clean loop.
                a = (length - 1 - local) / fade_out
                appear = 1.0
            else:
                a = 1.0
                appear = 1.0
            if a > 0.0:
                veil = Image.new("RGBA", image.size, (*PLUM_VEIL, 0))
                veil.putalpha(round(148 * a))
                image = Image.alpha_composite(image, veil)
                art = self.outro_art
                scale = 0.965 + 0.035 * appear
                offset_y = round((1.0 - appear) * 12)
                card = art.image
                if scale < 0.999:
                    nw, nh = round(card.width * scale), round(card.height * scale)
                    card = card.resize((nw, nh), Image.Resampling.LANCZOS)
                alpha = card.getchannel("A").point(lambda v, a=a: round(v * a))
                card.putalpha(alpha)
                px = round((self.width - card.width) / 2)
                py = round((self.height - card.height) / 2) - offset_y
                image.alpha_composite(card, (px, py))

        # Chapter ribbons (drawn after the outro check; there are none in outro).
        for ribbon in self.schedule:
            if ribbon.start <= index < ribbon.end:
                local = index - ribbon.start
                length = ribbon.length
                in_frames = min(6, max(3, length // 4))
                out_frames = min(4, max(3, length // 6))
                if ribbon.start == 0 and local < in_frames:
                    # The very first frame doubles as the static poster/social
                    # thumbnail, so the title pill is already fully present.
                    alpha = 1.0
                    dx = 0
                elif local < in_frames:
                    p = ease_out_cubic((local + 1) / in_frames)
                    alpha = p
                    dx = round(-14 * (1.0 - p))
                elif local >= length - 1 - out_frames:
                    p = (length - 1 - local) / out_frames
                    alpha = p
                    dx = round(6 * (1.0 - p))
                else:
                    alpha = 1.0
                    dx = 0
                if alpha > 0.01:
                    art = ribbon.art
                    tile = art.image
                    tile_alpha = tile.getchannel("A").point(lambda v, a=alpha: round(v * a))
                    tile = tile.copy()
                    tile.putalpha(tile_alpha)
                    # Anchor the pill itself at (18, 50) in the scene.
                    image.alpha_composite(tile, (18 - art.pad + dx, 50 - art.pad))
                break

        return image.convert("RGB")

    def frame_bytes(self, index: int) -> bytes:
        return self.compose(index).tobytes()


# ── Encoding / previews ────────────────────────────────────────────────────
def encode_gif(comp: Compositor, out: Path, max_colors: int = 256) -> None:
    out.parent.mkdir(parents=True, exist_ok=True)
    ffmpeg = shutil.which("ffmpeg")
    if not ffmpeg:
        raise SystemExit("ffmpeg is required to encode the GIF")
    filters = (
        f"[0:v]split[a][b];"
        f"[a]palettegen=max_colors={max_colors}:stats_mode=diff:reserve_transparent=0[p];"
        f"[b][p]paletteuse=dither=none:diff_mode=rectangle"
    )
    cmd = [
        ffmpeg,
        "-y",
        "-loglevel",
        "error",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgb24",
        "-s",
        f"{comp.width}x{comp.height}",
        "-r",
        str(comp.fps),
        "-i",
        "-",
        "-filter_complex",
        filters,
        "-loop",
        "0",
        str(out),
    ]
    proc = subprocess.Popen(cmd, stdin=subprocess.PIPE)
    assert proc.stdin is not None
    try:
        for i in range(comp.total):
            proc.stdin.write(comp.frame_bytes(i))
    finally:
        proc.stdin.close()
    code = proc.wait()
    if code != 0:
        raise SystemExit(f"ffmpeg exited with status {code}")


def save_previews(comp: Compositor, out_dir: Path) -> list[Path]:
    out_dir.mkdir(parents=True, exist_ok=True)
    marks = comp.marks
    f = comp.fps
    picks: list[tuple[str, int]] = [
        ("01_intro", marks["start"] + round(0.55 * f)),
        ("02_egg", marks["hatch"] - round(0.55 * f)),
        ("03_hatch", marks["hatch"] + round(0.50 * f)),
        ("04_baby_hearts", marks["hatch"] + round(2.70 * f)),
        ("05_child_clean", marks["child"] + round(2.25 * f)),
        ("06_teen_evolve", marks["teen"] + round(0.65 * f)),
        ("07_play", marks["play"] + round(1.75 * f)),
        ("08_play_result", marks["play_done"] + round(0.35 * f)),
        ("09_adult", marks["adult"] + round(0.65 * f)),
        ("10_spark", marks["form_spark"] + round(0.45 * f)),
        ("11_dewdrop", marks["form_dewdrop"] + round(0.45 * f)),
        ("12_pebble", marks["form_pebble"] + round(0.45 * f)),
        ("13_elder", marks["elder"] + round(0.65 * f)),
        ("14_night", marks["night"] + round(1.45 * f)),
        ("15_morning", marks["sunrise"] + round(0.50 * f)),
        ("16_outro", marks["outro"] + round(1.00 * f)),
    ]
    paths: list[Path] = []
    for name, idx in picks:
        idx = max(0, min(comp.total - 1, idx))
        path = out_dir / f"{name}_{idx:04d}.png"
        comp.compose(idx).save(path)
        paths.append(path)
    return paths


def contact_sheet(paths: list[Path], out: Path, cols: int = 2) -> None:
    """A downscaled QA sheet; full-resolution frames are saved alongside it."""
    thumbs = [Image.open(p).convert("RGB") for p in paths]
    tw, th = 500, 210
    rows = math.ceil(len(thumbs) / cols)
    pad = 8
    sheet = Image.new("RGB", (cols * tw + (cols + 1) * pad, rows * th + (rows + 1) * pad), (36, 27, 56))
    for i, thumb in enumerate(thumbs):
        thumb = thumb.resize((tw, th), Image.Resampling.LANCZOS)
        x = pad + (i % cols) * (tw + pad)
        y = pad + (i // cols) * (th + pad)
        sheet.paste(thumb, (x, y))
    sheet.save(out)


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--frames-dir", type=Path, default=DEFAULT_FRAMES)
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT)
    parser.add_argument("--preview-dir", type=Path, default=DEFAULT_PREVIEW)
    parser.add_argument("--preview", action="store_true", help="only save QA frames; skip GIF encode")
    parser.add_argument("--max-colors", type=int, default=256)
    args = parser.parse_args(argv)

    manifest = json.loads((args.frames_dir / "manifest.json").read_text())
    fps, cols, rows = manifest["fps"], manifest["cols"], manifest["rows"]
    cw, ch = manifest["cell_w"], manifest["cell_h"]
    total = manifest["frames"]
    dtype = np.dtype([("ch", "<u4"), ("fg", "<u4"), ("bg", "<u4"), ("bold", "u1")])
    raw = np.fromfile(args.frames_dir / "frames.bin", dtype=dtype)
    expected = total * rows * cols
    if raw.size != expected:
        raise SystemExit(f"frames.bin has {raw.size} cells, expected {expected}")
    frames = raw.reshape(total, rows, cols)
    marks = {m["name"]: m["frame"] for m in manifest["marks"]}

    comp = Compositor(frames, marks, fps, cols, rows, cw, ch)
    print(f"timeline: {total} frames at {fps} fps ({total / fps:.2f}s), {comp.width}x{comp.height}")
    print("ribbons:")
    for r in comp.schedule:
        print(
            f"  {r.start:4d}..{r.end:4d} ({r.length / fps:4.2f}s)  "
            f"{r.spec.title}  ·  {r.spec.detail}"
        )

    previews = save_previews(comp, args.preview_dir)
    contact_sheet(previews, args.preview_dir / "contact-sheet.png")
    print(f"previews: {len(previews)} frames + contact-sheet.png in {args.preview_dir}")
    if args.preview:
        return 0

    encode_gif(comp, args.out, args.max_colors)
    size_mb = args.out.stat().st_size / (1024 * 1024)
    print(f"wrote {args.out} ({size_mb:.2f} MiB)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
