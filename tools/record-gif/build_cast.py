#!/usr/bin/env python3
"""Turn the deterministic cast capture into the five companion portraits.

Pipeline:
  1. `cargo run --release --features demo-recorder --bin record-cast -- target/cast-frames`
  2. `python3 tools/record-gif/build_cast.py`

Each portrait is a real themed shell frame with a 3×2 stage board in its screen
area: Egg, Baby, Child, Teen, Adult, and Elder for that sprite family. The
speech bubble is hidden in the capture and every pet is centered, front-facing,
and rendered through the real app.
"""

from __future__ import annotations

import argparse
import sys
from dataclasses import dataclass
from pathlib import Path

from PIL import Image, ImageDraw

from termrec import BaseCompositor, Capture, contact_sheet, load_capture
from termrec.fonts import PIXEL_FONT, draw_tracked, load_var, tracked_width
from termrec.palette import (
    BLUE,
    CREAM,
    GOLD,
    GREEN,
    INK,
    LAVENDER,
    PEACH,
    PINK,
    PLUM_VEIL,
    TEAL,
)

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
DEFAULT_FRAMES = ROOT / "target" / "cast-frames"
DEFAULT_OUT = ROOT / "assets" / "companions"
DEFAULT_PREVIEW = ROOT / "target" / "cast-preview"

# The full 100 × 28 shell places the meadow screen at cells (10, 3) and sizes
# it 80 × 20 cells. At 10 × 20 px per cell that is the rectangle below.
SCREEN = (100, 60, 900, 460)
CROP_BOX = (285, 128, 715, 450)  # 430 × 322 around the centered pet, then 254 × 190


@dataclass(frozen=True)
class Cast:
    token: str
    name: str
    family: str
    accent: tuple[int, int, int]


@dataclass(frozen=True)
class Stage:
    token: str
    label: str
    accent: tuple[int, int, int]


CASTS = [
    Cast("clover", "Clover", "Classic", GREEN),
    Cast("cinder", "Cinder", "Ember", GOLD),
    Cast("coral", "Coral", "Tide", BLUE),
    Cast("fern", "Fern", "Sprout", PINK),
    Cast("wisp", "Wisp", "Floaty", LAVENDER),
]
STAGES = [
    Stage("egg", "EGG", PEACH),
    Stage("baby", "BABY", PINK),
    Stage("child", "CHILD", LAVENDER),
    Stage("teen", "TEEN", TEAL),
    Stage("adult", "ADULT", GOLD),
    Stage("elder", "ELDER", GREEN),
]

PANEL_W, PANEL_H = 254, 190
GAP_X, GAP_Y = 11, 8
MARGIN_X, MARGIN_Y = 8, 6
RADIUS = 14


def stage_panel(frame: Image.Image, accent: tuple[int, int, int], label: str, label_font) -> Image.Image:
    """Crop one real stage frame into a rounded, labelled meadow panel."""
    crop = frame.crop(CROP_BOX).resize((PANEL_W, PANEL_H), Image.Resampling.LANCZOS)
    mask = Image.new("L", (PANEL_W, PANEL_H), 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        (0, 0, PANEL_W - 1, PANEL_H - 1), radius=RADIUS, fill=255
    )
    panel = Image.new("RGBA", (PANEL_W, PANEL_H), (0, 0, 0, 0))
    panel.paste(crop, (0, 0), mask)

    draw = ImageDraw.Draw(panel)
    draw.rounded_rectangle(
        (1, 1, PANEL_W - 2, PANEL_H - 2), radius=RADIUS, outline=accent, width=2
    )

    # Small stage tag in the top-left corner, matching the game's paper pills.
    text_w = tracked_width(label_font, label, 0.3)
    pill_w = int(text_w + 34)
    pill_h = 24
    px, py = 8, 8
    draw.rounded_rectangle(
        (px, py, px + pill_w, py + pill_h),
        radius=8,
        fill=(*CREAM, 245),
        outline=accent,
        width=2,
    )
    draw.rounded_rectangle(
        (px + 7, py + 7, px + 17, py + 17),
        radius=3,
        fill=accent,
        outline=INK,
        width=1,
    )
    draw_tracked(draw, px + 23, py + pill_h / 2, label, label_font, INK, 0.3)
    return panel


def build_card(comp: BaseCompositor, capture: Capture, cast: Cast, label_font) -> Image.Image:
    base_index = capture.marks[f"{cast.token}_elder"]
    card = comp.base(base_index).convert("RGBA")

    board = Image.new("RGBA", (SCREEN[2] - SCREEN[0], SCREEN[3] - SCREEN[1]), (*PLUM_VEIL, 255))
    board_draw = ImageDraw.Draw(board)
    board_draw.rectangle((0, 0, board.width - 1, board.height - 1), outline=cast.accent, width=2)

    for index, stage in enumerate(STAGES):
        frame_index = capture.marks[f"{cast.token}_{stage.token}"]
        frame = comp.base(frame_index).convert("RGB")
        panel = stage_panel(frame, stage.accent, stage.label, label_font)
        col, row = index % 3, index // 3
        x = MARGIN_X + col * (PANEL_W + GAP_X)
        y = MARGIN_Y + row * (PANEL_H + GAP_Y)
        board.alpha_composite(panel, (x, y))

    card.alpha_composite(board, (SCREEN[0], SCREEN[1]))
    return card.convert("RGB")


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--frames-dir", type=Path, default=DEFAULT_FRAMES)
    parser.add_argument("--out-dir", type=Path, default=DEFAULT_OUT)
    parser.add_argument("--preview-dir", type=Path, default=DEFAULT_PREVIEW)
    args = parser.parse_args(argv)

    capture = load_capture(args.frames_dir)
    comp = BaseCompositor(capture)
    args.out_dir.mkdir(parents=True, exist_ok=True)
    args.preview_dir.mkdir(parents=True, exist_ok=True)
    label_font = load_var(PIXEL_FONT, 17, 700)

    paths: list[Path] = []
    for cast in CASTS:
        card = build_card(comp, capture, cast, label_font)
        path = args.out_dir / f"{cast.token}.png"
        card.save(path)
        paths.append(path)
        print(f"wrote {path} ({card.width} × {card.height})")

    contact_sheet(paths, args.preview_dir / "contact-sheet.png", thumb_size=(500, 280))
    print(f"previews: contact-sheet.png in {args.preview_dir}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
