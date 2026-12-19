#!/usr/bin/env python3
"""Turn the deterministic lifecycle capture into the Termagotchi README GIF.

Pipeline:
  1. `cargo run --release --features demo-recorder --bin record-demo -- target/demo-frames`
  2. `python tools/record-gif/build_gif.py`

Cell rasterization, fonts, ribbon art, and ffmpeg encoding come from the shared
`termrec` package; this script owns the Termagotchi lifecycle storyboard.
"""

from __future__ import annotations

import argparse
import sys
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

from termrec import (
    BaseCompositor,
    Capture,
    RibbonSpec,
    TimedRibbon,
    contact_sheet,
    draw_ribbon_frame,
    ease_out_cubic,
    encode_gif,
    load_capture,
    make_schedule,
)
from termrec.fonts import (
    MONO_FONT,
    PIXEL_FONT,
    draw_centered_tracked,
    draw_sparkle,
    draw_tracked,
    load_var,
    tracked_width,
)
from termrec.palette import (
    AMBER,
    BLUE,
    CREAM,
    GOLD,
    GREEN,
    INK,
    LAVENDER,
    PAPER,
    PEACH,
    PINK,
    PLUM_VEIL,
    STAGE_GEMS,
    TEAL,
    mix,
)

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
DEFAULT_FRAMES = ROOT / "target" / "demo-frames"
DEFAULT_OUT = ROOT / "assets" / "termagotchi.gif"
DEFAULT_PREVIEW = ROOT / "target" / "demo-preview"

FORM_FLASH = (1.0, 0.66, 0.36, 0.14)  # four-frame soft flash when adult forms swap


# ── Outro card ─────────────────────────────────────────────────────────────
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
    word = "Termagotchi"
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
        "A cozy pixel companion for your terminal.",
        tag_font,
        (0x5D, 0x4B, 0x73),
        0.2 * S,
    )

    # Call-to-action pill.
    cta_font = load_var(MONO_FONT, 13.5 * S, 720)
    cta = "github.com/KakiGit/Termagotchi"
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
            RibbonSpec("Termagotchi", "A cozy pixel companion for your terminal", GOLD),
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
    return make_schedule(raw, frames, min_length=sec(0.32))


# ── Frame composition ──────────────────────────────────────────────────────
class Compositor(BaseCompositor):
    def __init__(self, capture: Capture):
        super().__init__(capture)
        self.schedule = build_schedule(capture.marks, capture.total, capture.fps)
        self.outro_art = render_outro_card()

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
                draw_ribbon_frame(image, ribbon, index, hold_first_frame=True)
                break

        return image.convert("RGB")


# ── Encoding / previews ────────────────────────────────────────────────────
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

def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--frames-dir", type=Path, default=DEFAULT_FRAMES)
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT)
    parser.add_argument("--preview-dir", type=Path, default=DEFAULT_PREVIEW)
    parser.add_argument("--preview", action="store_true", help="only save QA frames; skip GIF encode")
    parser.add_argument("--max-colors", type=int, default=256)
    args = parser.parse_args(argv)

    comp = Compositor(load_capture(args.frames_dir))
    print(
        f"timeline: {comp.total} frames at {comp.fps} fps "
        f"({comp.total / comp.fps:.2f}s), {comp.width}x{comp.height}"
    )
    print("ribbons:")
    for r in comp.schedule:
        print(
            f"  {r.start:4d}..{r.end:4d} ({r.length / comp.fps:4.2f}s)  "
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
