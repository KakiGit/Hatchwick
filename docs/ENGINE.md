# Hatchwick Shell Game Engine

Hatchwick is both a game and a small shell game engine that other developers can build on. The engine lives in [`src/engine`](../src/engine) and is exported from the crate root as `hatchwick::engine`. It is dependency-free at the GPU layer, works over SSH/tmux, and adds no extra crates beyond the game's single `crossterm` dependency.

The 3D Studio in the game (`V` in Hearth mode) is built on this engine.

```sh
# Run the engine demo: orbiting crystal, mouse drag, zoom, GPU/CPU badge
cargo run --example engine_spin
```

## What is in the box

| Module | Purpose |
| --- | --- |
| `math` | `Vec3`, column-major `Mat4`, perspective/look-at, orbit `Camera` |
| `mesh` | `Vertex` + indexed `Mesh` and procedural sphere, cube, cylinder, and cone primitives |
| `framebuffer` | CPU RGBA `Framebuffer` and `Rgb` color helpers |
| `raster` | Pure-Rust z-buffered software rasterizer with directional shading |
| `gpu` | Runtime-loaded headless EGL + OpenGL ES renderer (no link-time GPU dependency) |
| `caps` | Terminal capability probes: truecolor, kitty/sixel/iTerm2 hints, tmux, and cell pixel size |
| `display` | Converts framebuffers to terminal cells: half-block `▀` or HD 2×2 quadrant blocks |
| `viewport` | Reusable render target that picks GPU or CPU, resizes, renders, and blits to a `Canvas` |

Minimal usage:

```rust
use hatchwick::engine::prelude::*;
use hatchwick::ui::Canvas;

let mesh = Mesh::sphere(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0), Rgb::hex(0xFF9EC4), 24, 16);
let camera = Camera::default();

// `Quadrant` packs 2×2 pixels per terminal cell. It tries headless EGL/GLES
// first and transparently falls back to the software rasterizer.
let mut viewport = Viewport::new(80, 20, PixelMode::Quadrant);
viewport.render(&mesh, &camera, Rgb::hex(0x1B1430));

let mut canvas = Canvas::new(80, 20);
viewport.blit(&mut canvas, 0, 0);
```

`Viewport::backend()` reports which backend is active:

```text
GPU (NVIDIA GeForce RTX 5070/PCIe/SSE2, OpenGL ES 3.2 NVIDIA 620.85.02)
CPU software fallback (no usable EGL display)
```

## Research notes: what terminals can actually do

### Higher resolution and terminal font size

Text terminals expose a grid of character cells, not pixels. On a normal 2:1 cell, a Unicode block glyph can carry sub-cell pixels:

- **Half blocks** (`▀`, `▄`, `█`) pack **1×2 pixels per cell** using foreground/background colors. This is Hatchwick's 2D pixel-art mode.
- **Quadrant blocks** (`▘ ▝ ▀ ▖ ▌ ▞ ▛ ▗ ▚ ▐ ▜ ▄ ▙ ▟ █`, U+2596–U+259F) pack **2×2 pixels per cell**. That is 4× the pixel count of one text cell and 2× the horizontal detail of half blocks. Every UTF-8 terminal, tmux, and SSH session can display them without graphics passthrough.

`display::blit_quadrant` chooses the best two-color partition of each 2×2 pixel square: it tests the 14 non-trivial foreground masks and picks the one with the lowest squared RGB error. This keeps four colors readable where two-color subpixel sampling is not possible.

Cell size in physical pixels can be queried with `TIOCGWINSZ` (`ws_xpixel`, `ws_ypixel` divided by `ws_col`, `ws_row`); see `caps::cell_pixel_size`. Smaller terminal fonts or zooming out (`Ctrl+-`, `Cmd+-`) create more cells and therefore more pixels. The game adapts to the grid it is given.

**What about nested tmux or changing the font from the app?** tmux is a terminal multiplexer, not a font renderer: its panes inherit the outer terminal's font, so a nested tmux with a "smaller font" does not exist as a portable feature. Escape sequences for font-size changes are terminal-specific (xterm font ops, kitty remote control, WezTerm config), and there is no portable "set font size" sequence. Hatchwick therefore focuses on what is portable: more pixels per cell, adaptive cell sizes, and truecolor block rendering. If you control the terminal profile, a smaller font or zooming out gives the app a larger grid to fill.

### Graphics protocol landscape

| Technique | Pixel fidelity | Portability | Notes |
| --- | --- | --- | --- |
| Half-block / quadrant blocks | Cell-quantized, 2×2 pixels/cell max | Universal UTF-8 terminals, tmux, SSH | Truecolor required for full palette; no image size limits |
| Kitty graphics protocol | Pixel-perfect, GPU-composited in kitty/Ghostty/WezTerm/Konsole | Requires capable terminal; tmux needs passthrough/allow-passthrough | Supports PNG/RGB payloads, placements, z-order |
| Sixel | Pixel-perfect raster | foot, mlterm, contour, xterm with sixel, WezTerm; tmux passthrough is best-effort | Large payloads and slower over SSH |
| iTerm2 OSC 1337 images | Pixel-perfect raster | iTerm2 and compatible terminals | Simple inline image protocol |

Hatchwick's engine uses the universal block-cell path today and leaves room for a protocol backend that uploads a viewport texture directly. `TerminalCapabilities` already probes kitty/sixel/iTerm2 environment hints.

### Headless GPU rendering

There is no need for a window to use the GPU from a terminal game. The engine:

1. Loads `libEGL` and `libGLESv2` at runtime with `dlopen`/`dlsym` (no link-time dependency, and builds still work on machines without GPU libraries).
2. Creates a headless EGL display using `EGL_EXT_platform_device` or `EGL_MESA_platform_surfaceless` (falling back to the default EGL display), then an OpenGL ES 2/3 context with no window surface.
3. Renders into an off-screen framebuffer object (RGBA8 color + depth24 renderbuffer) with a small vertex/fragment shader matching the software lighting.
4. Reads pixels back with `glReadPixels`, flips the rows, and packs them into terminal cells.

If any step fails — missing libraries, no EGL display, shader/FBO failure, a GL error during a draw, or a resize failure — `Viewport` logs the reason in `RenderBackend::Software` and draws with the pure-Rust rasterizer instead. `HATCHWICK_GPU=0` (or `off`, `false`, `cpu`) forces the CPU path. The GPU path was selected automatically on the NVIDIA RTX 5070 test machine with OpenGL ES 3.2 via headless EGL; the CPU renderer produces the same framing and shading and is covered by tests.

### Mouse and keyboard input

- The terminal layer enables SGR mouse reporting (`1006`) with button and drag tracking (`1000` + `1002`) through crossterm, plus the Kitty keyboard protocol when supported for key-release events.
- In Hatchwick's 3D Studio, left-button drag orbits (`yaw`/`pitch`), the wheel zooms, and `R` resets the camera. In the main game, the care action bars are clickable.
- Raw mode, alternate screen, mouse capture, and cursor visibility are always restored on drop and in a panic hook.

## Notes on limits and future work

- `glReadPixels` is a synchronous readback. It is cheap for a small viewport (Hatchwick renders a few thousand triangles into a grid-sized framebuffer), but a future Kitty graphics backend could keep frames on the GPU and send compressed pixel data without readback.
- Quadrant blocks cannot represent more than two colors per 2×2 square; dithering or a Kitty/Sixel backend would be needed for photographic images.
- Terminals report cell pixel size inconsistently. The engine defaults to square-ish quadrant pixels and computes physical aspect from the cell rectangle; if a terminal reports `ws_xpixel`/`ws_ypixel`, the capability probe exposes it for games that want exact ratios.

## References and further reading

- Unicode Standard, *Block Elements* (U+2580–U+259F): <https://www.unicode.org/charts/PDF/U2580.pdf>
- Kitty, *Terminal graphics protocol*: <https://sw.kovidgoyal.net/kitty/graphics-protocol/>
- Kitty, *Keyboard protocol*: <https://sw.kovidgoyal.net/kitty/keyboard-protocol/>
- VT340 / Sixel graphics reference: <https://www.vt100.net/docs/vt3xx-gp/chapter14.html>
- iTerm2, *Inline Images Protocol*: <https://iterm2.com/documentation-images.html>
- XTerm, *Control Sequences* (mouse tracking 1000/1002/1006, window/cell size queries): <https://invisible-island.net/xterm/ctlseqs/ctlseqs.html>
- crossterm source and docs (event decoding and mouse capture): <https://github.com/crossterm-rs/crossterm>
- Khronos, *EGL 1.5 Specification* and `EGL_EXT_platform_device`: <https://registry.khronos.org/EGL/extensions/EXT/EGL_EXT_platform_device.txt>
- Mesa, `EGL_MESA_platform_surfaceless`: <https://registry.khronos.org/EGL/extensions/MESA/EGL_MESA_platform_surfaceless.txt>
- Khronos, *OpenGL ES 3.0 / GLSL ES 3.00 Specifications*: <https://registry.khronos.org/OpenGL/index_es.php>
- Mesa EGL documentation (surfaceless and device platforms): <https://docs.mesa3d.org/egl.html>
- Linus Åkesson, *The TTY demystified*: <http://www.linusakesson.net/programming/tty/>
