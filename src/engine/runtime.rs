//! Engine runtime: starts the terminal, owns the graphics context, and drives
//! the game loop. Games implement [`ShellGame`] and run on top of this.

use std::io;
use std::time::Duration;

use crossterm::event::{KeyEvent, MouseEvent};

use crate::clock::{Delta, Ticker, unix_now};
use crate::ui::Canvas;

use super::caps::colors_enabled;
use super::graphics::{EngineConfig, EngineGraphics};
use super::terminal::{InputEvent, Terminal};

/// The game contract consumed by the engine loop.
pub trait ShellGame {
    /// Called once after the terminal and renderer are ready.
    fn on_ready(&mut self, _keyboard_enhanced: bool) {}

    /// Advance simulation by one active frame or an away gap.
    fn update(&mut self, delta: Delta, now: u64);

    fn handle_key(&mut self, key: KeyEvent, now: u64);

    fn handle_mouse(&mut self, mouse: MouseEvent, width: u16, height: u16, now: u64);

    /// Draw one full frame into the engine-owned canvas using the engine's
    /// shared graphics context and resolution mode.
    fn draw(&mut self, canvas: &mut Canvas, graphics: &mut EngineGraphics);

    fn should_quit(&self) -> bool;

    fn poll_interval(&self) -> Duration;
}

/// Started shell engine session. Owns the terminal, input decoding, and the
/// single graphics backend/resolution mode used by the whole game.
pub struct Engine {
    terminal: Terminal,
    graphics: EngineGraphics,
}

impl Engine {
    /// Start the engine with configuration from the environment.
    pub fn start() -> io::Result<Self> {
        Self::start_with(EngineConfig::from_env())
    }

    /// Start the engine with explicit configuration.
    pub fn start_with(config: EngineConfig) -> io::Result<Self> {
        let terminal = Terminal::enter()?;
        let graphics = EngineGraphics::new(config);
        Ok(Self { terminal, graphics })
    }

    pub fn graphics(&self) -> &EngineGraphics {
        &self.graphics
    }

    /// Run a game on top of the engine until it asks to quit.
    pub fn run_game<G: ShellGame>(&mut self, game: &mut G) -> io::Result<()> {
        let mut ticker = Ticker::new();
        game.on_ready(self.terminal.keyboard_enhanced());
        loop {
            let now = unix_now();
            game.update(ticker.sample(), now);
            if game.should_quit() {
                break;
            }
            self.present(game)?;

            let mut wait = game.poll_interval();
            while let Some(input) = self.terminal.read_event(wait)? {
                match input {
                    InputEvent::Key(key) => game.handle_key(key, unix_now()),
                    InputEvent::Mouse(mouse) => {
                        let (width, height) = self.terminal.size()?;
                        game.handle_mouse(mouse, width, height, unix_now());
                    }
                    InputEvent::Redraw => {}
                }
                wait = Duration::ZERO;
                if game.should_quit() {
                    break;
                }
            }
            if game.should_quit() {
                break;
            }
        }
        Ok(())
    }

    fn present<G: ShellGame>(&mut self, game: &mut G) -> io::Result<()> {
        let (width, height) = self.terminal.size()?;
        let mut canvas = Canvas::new(width, height);
        if !colors_enabled() {
            canvas = canvas.without_color();
        }
        game.draw(&mut canvas, &mut self.graphics);
        self.terminal.present(canvas)
    }
}
