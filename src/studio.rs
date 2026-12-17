//! State for the interactive 3D companion studio.

use std::cell::RefCell;

use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};

use crate::engine::{Camera, Viewport};

const DRAG_YAW_SPEED: f32 = 0.035;
const DRAG_PITCH_SPEED: f32 = 0.028;
const MIN_PITCH: f32 = -0.2;
const MAX_PITCH: f32 = 1.25;
const MIN_DISTANCE: f32 = 2.6;
const MAX_DISTANCE: f32 = 9.0;

pub(crate) struct StudioState {
    pub camera: Camera,
    pub viewport: RefCell<Option<Viewport>>,
    dragging: bool,
    last_cursor: Option<(u16, u16)>,
}

impl StudioState {
    pub fn new() -> Self {
        Self {
            camera: Camera::default(),
            viewport: RefCell::new(None),
            dragging: false,
            last_cursor: None,
        }
    }

    pub fn reset_camera(&mut self) {
        self.camera = Camera::default();
        self.dragging = false;
        self.last_cursor = None;
    }

    pub fn rotate(&mut self, dx: f32, dy: f32) {
        self.camera.yaw -= dx * DRAG_YAW_SPEED;
        self.camera.pitch = (self.camera.pitch + dy * DRAG_PITCH_SPEED).clamp(MIN_PITCH, MAX_PITCH);
    }

    pub fn orbit_step(&mut self, dx: f32, dy: f32) {
        self.camera.yaw += dx;
        self.camera.pitch = (self.camera.pitch + dy).clamp(MIN_PITCH, MAX_PITCH);
    }

    /// Positive steps zoom in, negative steps zoom out.
    pub fn zoom(&mut self, steps: f32) {
        self.camera.distance =
            (self.camera.distance * 0.9_f32.powf(steps)).clamp(MIN_DISTANCE, MAX_DISTANCE);
    }

    /// Handle a mouse event while the studio is open.
    pub fn handle_mouse(&mut self, mouse: MouseEvent) -> bool {
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                self.dragging = true;
                self.last_cursor = Some((mouse.column, mouse.row));
                true
            }
            MouseEventKind::Drag(MouseButton::Left) if self.dragging => {
                if let Some((last_x, last_y)) = self.last_cursor {
                    let dx = f32::from(mouse.column) - f32::from(last_x);
                    let dy = f32::from(mouse.row) - f32::from(last_y);
                    self.rotate(dx, dy);
                }
                self.last_cursor = Some((mouse.column, mouse.row));
                true
            }
            MouseEventKind::Up(MouseButton::Left) => {
                self.dragging = false;
                self.last_cursor = None;
                true
            }
            MouseEventKind::ScrollUp => {
                self.zoom(1.0);
                true
            }
            MouseEventKind::ScrollDown => {
                self.zoom(-1.0);
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyModifiers;

    fn mouse(kind: MouseEventKind, column: u16, row: u16) -> MouseEvent {
        MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        }
    }

    #[test]
    fn drag_rotates_and_clamps_camera() {
        let mut studio = StudioState::new();
        let start_yaw = studio.camera.yaw;
        studio.handle_mouse(mouse(MouseEventKind::Down(MouseButton::Left), 10, 10));
        studio.handle_mouse(mouse(MouseEventKind::Drag(MouseButton::Left), 20, 400));
        assert!(studio.camera.yaw < start_yaw);
        assert!(studio.camera.pitch <= MAX_PITCH);
        assert!(studio.camera.pitch > 1.0);
    }

    #[test]
    fn wheel_zooms_within_limits() {
        let mut studio = StudioState::new();
        for _ in 0..50 {
            studio.zoom(1.0);
        }
        assert!((studio.camera.distance - MIN_DISTANCE).abs() < 1e-4);
        for _ in 0..50 {
            studio.zoom(-1.0);
        }
        assert!((studio.camera.distance - MAX_DISTANCE).abs() < 1e-4);
    }
}
