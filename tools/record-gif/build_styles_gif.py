#!/usr/bin/env python3
"""Turn the deterministic shell capture into the style + Journal showcase GIF.

Pipeline:
  1. `cargo run --release --features demo-recorder --bin record-styles -- target/style-frames`
  2. `python tools/record-gif/build_styles_gif.py`

The skin switches are direct in the capture harness, so the style picker menu
never appears in the recording. A small caption strip below the terminal names
each shell and explains the Journal tour.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from PIL import Image, ImageDraw

from termrec import BaseCompositor, Capture, contact_sheet, encode_gif, load_capture
from termrec.fonts import MONO_FONT, PIXEL_FONT, load_var, tracked_width
from termrec.palette import (
    BLUE,
    CREAM,
    GOLD,
    GREEN,
    PINK,
    PLUM_VEIL,
    TEAL,
    mix,
)

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
DEFAULT_FRAMES = ROOT / "target" / "style-frames"
DEFAULT_OUT = ROOT / "assets" / "shells-journal.gif"
DEFAULT_PREVIEW = ROOT / "target" / "style-preview"

STRIP_H = 66
LAVENDER = (0xB8, 0xA7, 0xFF)

# mark name -> (title, detail, accent)
CAPTIONS: dict[str, tuple[str, str, tuple[int, int, int]]] = {
    "start": ("MEADOW MINT", "green shell · flowers, dinos & stars", GREEN),
    "berry": ("BERRY POP", "cream & pink · hearts, stars & sweets", PINK),
    "sky": ("SKY SCOUT", "blue sky · planets, rockets & cars", BLUE),
    "honey": ("HONEY SUN", "warm yellow · suns, chicks & sweets", (0xF5, 0xB9, 0x42)),
    "twilight": ("TWILIGHT PLUM", "lavender night · moons, stars & rockets", LAVENDER),
    "frameless": ("FRAMELESS", "no shell · just the meadow and clean rails", TEAL),
    "meadow_return": ("MEADOW MINT", "back to the default green shell", GREEN),
    "journal": (
        "POCKET JOURNAL",
        "badges · hearth level · counts right on the screen",
        GOLD,
    ),
    "journal_guide": (
        "POCKET JOURNAL",
        "field guide · 18 meadow looks to discover",
        GOLD,
    ),
    "journal_wishes": (
        "POCKET JOURNAL",
        "little wishes · gentle goals with no timers",
        GOLD,
    ),
}


class ShellsCompositor(BaseCompositor):
    def __init__(self, capture: Capture):
        super().__init__(capture)
        self.tui_width, self.tui_height = self.width, self.height
        self.height = self.tui_height + STRIP_H
        self.caption_marks = sorted(
            (frame, name)
            for name, frame in self.marks.items()
            if name in CAPTIONS
        )
        self.title_font = load_var(PIXEL_FONT, 29, 700)
        self.detail_font = load_var(MONO_FONT, 15, 500)
        self.brand_font = load_var(PIXEL_FONT, 21, 650)

    def caption_at(self, index: int) -> tuple[str, str, tuple[int, int, int]]:
        current = CAPTIONS["start"]
        for frame, name in self.caption_marks:
            if frame > index:
                break
            current = CAPTIONS[name]
        return current

    def compose(self, index: int) -> Image.Image:
        image = Image.new("RGB", (self.width, self.height), PLUM_VEIL)
        image.paste(self.base(index).convert("RGB"), (0, 0))

        title, detail, accent = self.caption_at(index)
        draw = ImageDraw.Draw(image)
        strip_y = self.tui_height
        draw.rectangle((0, strip_y, self.width, strip_y + 2), fill=accent)
        # One-row caption card: coloured gem, title + detail, brand at right.
        gem = 16
        gy = strip_y + (STRIP_H - gem) // 2
        draw.rounded_rectangle(
            (24, gy, 24 + gem, gy + gem),
            radius=4,
            fill=accent,
            outline=mix(accent, PLUM_VEIL, 0.25),
            width=1,
        )
        draw.text(
            (52, strip_y + 21),
            title,
            font=self.title_font,
            fill=CREAM,
            anchor="lm",
        )
        draw.text(
            (53, strip_y + 46),
            detail,
            font=self.detail_font,
            fill=(0xD8, 0xCC, 0xEE),
            anchor="lm",
        )
        brand = "Termagotchi"
        brand_w = tracked_width(self.brand_font, brand, 0.2)
        draw.text(
            (self.width - 26 - brand_w, strip_y + STRIP_H / 2),
            brand,
            font=self.brand_font,
            fill=accent,
            anchor="lm",
        )
        return image


def save_previews(comp: ShellsCompositor, out_dir: Path) -> list[Path]:
    out_dir.mkdir(parents=True, exist_ok=True)
    picks = [
        "start",
        "berry",
        "sky",
        "honey",
        "twilight",
        "frameless",
        "journal",
        "journal_guide",
        "journal_wishes",
    ]
    paths: list[Path] = []
    for order, name in enumerate(picks, start=1):
        frame = comp.marks.get(name)
        if frame is None:
            continue
        idx = min(frame + 14, comp.total - 1)
        path = out_dir / f"{order:02d}_{name}_{idx:04d}.png"
        comp.compose(idx).save(path)
        paths.append(path)
    return paths


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--frames-dir", type=Path, default=DEFAULT_FRAMES)
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT)
    parser.add_argument("--preview-dir", type=Path, default=DEFAULT_PREVIEW)
    parser.add_argument("--preview", action="store_true", help="only save QA frames")
    parser.add_argument("--max-colors", type=int, default=256)
    args = parser.parse_args(argv)

    comp = ShellsCompositor(load_capture(args.frames_dir))
    print(
        f"timeline: {comp.total} frames at {comp.fps} fps "
        f"({comp.total / comp.fps:.2f}s), {comp.width}x{comp.height}"
    )
    previews = save_previews(comp, args.preview_dir)
    contact_sheet(
        previews,
        args.preview_dir / "contact-sheet.png",
        thumb_size=(500, 313),
    )
    print(f"previews: {len(previews)} frames + contact-sheet.png in {args.preview_dir}")
    if args.preview:
        return 0

    encode_gif(comp, args.out, args.max_colors)
    size_mb = args.out.stat().st_size / (1024 * 1024)
    print(f"wrote {args.out} ({size_mb:.2f} MiB)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
