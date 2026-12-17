//! # Hatchwick Shell Game Engine
//!
//! A small, dependency-light toolkit for building games in the terminal:
//!
//! - [`Framebuffer`] and [`Rgb`] for truecolor pixel output.
//! - [`Mesh`] primitives and [`Camera`] math for 3D scenes.
//! - [`GpuRenderer`] (headless EGL + OpenGL ES, loaded at runtime) with a
//!   pure-Rust [`SoftwareRenderer`] fallback.
//! - [`Viewport`] to render a 3D scene and blit it into terminal cells using
//!   half-block or HD 2×2 quadrant cells.
//! - [`TerminalCapabilities`] for environment and cell-pixel probing.
//!
//! See `docs/ENGINE.md` for a guide and references.

pub mod caps;
pub mod display;
pub mod framebuffer;
pub mod gpu;
pub mod math;
pub mod mesh;
pub mod raster;
pub mod viewport;

pub use caps::{TerminalCapabilities, gpu_disabled_by_env};
pub use display::{PixelMode, blit};
pub use framebuffer::{Framebuffer, Rgb};
pub use gpu::GpuRenderer;
pub use math::{Camera, Mat4, Vec3};
pub use mesh::{Mesh, Vertex};
pub use raster::{RenderStats, SoftwareRenderer};
pub use viewport::{RenderBackend, Viewport};

/// Common imports for shell games built on the engine.
pub mod prelude {
    pub use super::{
        Camera, Framebuffer, Mat4, Mesh, PixelMode, RenderBackend, Rgb, SoftwareRenderer, Vec3,
        Viewport,
    };
}
