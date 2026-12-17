#!/usr/bin/env python3
"""Turn the deterministic Delve capture into the battle + loot reveal GIF.

Pipeline:
  1. `cargo run --release --features demo-recorder --bin record-demo -- --battle target/battle-frames`
  2. `python tools/record-gif/build_battle_gif.py`

Reuses the cell rasterizer, chapter pills, and ffmpeg encoder from
`build_gif.py`, with a ribbon schedule tuned for the battle and loot ceremony.
"""

from __future__ import annotations

import argparse
import json
import math
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))

from build_gif import (  # noqa: E402
    AMBER,
    BLUE,
    CellRenderer,
    GOLD,
    INK,
    LAVENDER,
    PAPER,
    PINK,
    PLUM_VEIL,
    RibbonSpec,
    TEAL,
    contact_sheet,
    ease_out_cubic,
    encode_gif,
    render_ribbon,
)

DEFAULT_FRAMES = ROOT / "target" / "battle-frames"
DEFAULT_OUT = ROOT / "assets" / "hatchwick-delve.gif"
DEFAULT_PREVIEW = ROOT / "target" / "battle-preview"


class BattleCompositor:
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

        # A brief warm flash accents the exact moment the Delve ends.
        victory = self.marks.get("victory")
        if victory is not None:
            age = index - victory
            if 0 <= age < 3:
                alpha = (54, 26, 8)[age]
                image = Image.alpha_composite(
                    image, Image.new("RGBA", image.size, (255, 247, 224, alpha))
                )

        for ribbon in self.schedule:
            if ribbon.start <= index < ribbon.end:
                local = index - ribbon.start
                length = ribbon.length
                in_frames = min(6, max(3, length // 4))
                out_frames = min(4, max(3, length // 6))
                if local < in_frames:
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
                    tile = art.image.copy()
                    tile_alpha = tile.getchannel("A").point(lambda v, a=alpha: round(v * a))
                    tile.putalpha(tile_alpha)
                    # Keep the pill clear of the HUD and loot panel.
                    image.alpha_composite(tile, (18 - art.pad + dx, 50 - art.pad))
                break
        return image.convert("RGB")

    def frame_bytes(self, index: int) -> bytes:
        return self.compose(index).tobytes()


def build_schedule(marks: dict[str, int], frames: int, fps: int) -> list[TimedRibbon]:
    sec = lambda s: round(s * fps)  # noqa: E731
    start = marks.get("battle", 0)
    victory = marks["victory"]
    end = marks.get("end", frames)
    raw: list[tuple[int, int, RibbonSpec]] = [
        (
            start,
            start + sec(2.15),
            RibbonSpec("Delve", "Survivor-style battle", TEAL),
        ),
        (
            victory,
            min(victory + sec(3.4), end),
            RibbonSpec("Loot reveal", "Epic + Legendary drops", GOLD),
        ),
    ]
    timed: list[TimedRibbon] = []
    for index, (a, b, spec) in enumerate(raw):
        a = max(start, a)
        b = min(end, b)
        if index + 1 < len(raw):
            b = min(b, raw[index + 1][0])
        if b > a:
            timed.append(TimedRibbon(a, b, spec, render_ribbon(spec)))
    return timed


class TimedRibbon:
    def __init__(self, start: int, end: int, spec: RibbonSpec, art):
        self.start = start
        self.end = end
        self.spec = spec
        self.art = art

    @property
    def length(self) -> int:
        return self.end - self.start


def save_previews(comp: BattleCompositor, out_dir: Path) -> list[Path]:
    out_dir.mkdir(parents=True, exist_ok=True)
    f = comp.fps
    marks = comp.marks
    battle = marks.get("battle", 0)
    victory = marks["victory"]
    landed = marks.get("loot_landed", victory + round(0.9 * f))
    end = marks.get("end", comp.total)
    picks: list[tuple[str, int]] = [
        ("01_battle_open", battle + round(0.55 * f)),
        ("02_battle_mid", battle + round(2.8 * f)),
        ("03_battle_late", victory - round(0.4 * f)),
        ("04_drop_start", victory + round(0.25 * f)),
        ("05_drop_falling", victory + round(0.55 * f)),
        ("06_drop_imminent", victory + round(0.82 * f)),
        ("07_shockwave", landed + round(0.12 * f)),
        ("08_reveal_hold", landed + round(2.1 * f)),
        ("09_reveal_end", max(0, end - round(0.5 * f))),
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

    comp = BattleCompositor(frames, marks, fps, cols, rows, cw, ch)
    print(f"timeline: {total} frames at {fps} fps ({total / fps:.2f}s), {comp.width}x{comp.height}")
    for ribbon in comp.schedule:
        print(
            f"  {ribbon.start:4d}..{ribbon.end:4d} ({ribbon.length / fps:4.2f}s)  "
            f"{ribbon.spec.title}  ·  {ribbon.spec.detail}"
        )

    previews = save_previews(comp, args.preview_dir)
    contact_sheet(previews, args.preview_dir / "contact-sheet.png", cols=3)
    print(f"previews: {len(previews)} frames + contact-sheet.png in {args.preview_dir}")
    if args.preview:
        return 0

    encode_gif(comp, args.out, args.max_colors)
    size_mb = args.out.stat().st_size / (1024 * 1024)
    print(f"wrote {args.out} ({size_mb:.2f} MiB)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
