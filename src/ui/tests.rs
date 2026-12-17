use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::*;
use crate::app::App;
use crate::game::battle::BATTLE_DURATION;
use crate::game::items::DEPOT_SLOTS;
use crate::game::{DeathCause, Game, Species, Stage};
use crate::store::Store;

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn temp_store() -> (TempDir, Store) {
    let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = env::temp_dir().join(format!("hatchwick-ui-test-{}-{id}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    let store = Store::new(dir.join("save.txt"));
    (TempDir(dir), store)
}

fn press(app: &mut App, code: KeyCode, now: u64) {
    app.handle_key(KeyEvent::new(code, KeyModifiers::NONE), now);
}

fn screen_text(canvas: &Canvas) -> String {
    let mut out = String::new();
    for y in 0..canvas.height() {
        for x in 0..canvas.width() {
            out.push(canvas.get(x, y).map_or(' ', |cell| cell.ch));
        }
        out.push('\n');
    }
    out
}

fn pixel_cell_count(canvas: &Canvas) -> usize {
    const GLYPHS: &str = "▘▝▀▖▌▞▛▗▚▐▜▄▙▟█";
    canvas
        .cells()
        .iter()
        .filter(|cell| {
            GLYPHS.contains(cell.ch)
                && (matches!(cell.bg, crossterm::style::Color::Rgb { .. })
                    || matches!(cell.fg, crossterm::style::Color::Rgb { .. }))
        })
        .count()
}

fn child_game() -> Game {
    let mut game = Game::new("Mochi", 1, 9);
    game.stage = Stage::Child;
    game.age = 1_800.0;
    game.satiety = 60.0;
    game.happiness = 70.0;
    game.energy = 90.0;
    game.hygiene = 80.0;
    game.health = 100.0;
    game.weight = 8.0;
    game
}

fn loaded_app(store: &Store, game: &Game, now: u64) -> App {
    store.save(game, now).expect("save");
    App::new(store.clone(), now, 1)
}

#[test]
fn name_screen_shows_the_prompt_and_default_generation() {
    let (_dir, store) = temp_store();
    let app = App::new(store, 100, 1);
    let canvas = render(&app, 80, 24);
    let text = screen_text(&canvas);

    assert_eq!(canvas.cells().len(), 80 * 24);
    assert!(text.contains("HATCHWICK"));
    assert!(text.contains("Name your pet (Enter for Mochi):"));
    assert!(text.contains("Generation 1 - your first egg."));
}

#[test]
fn main_screen_shows_pixel_scene_symbol_bars_and_controls() {
    let (_dir, store) = temp_store();
    let app = loaded_app(&store, &child_game(), 100);
    let canvas = render(&app, 80, 24);
    let text = screen_text(&canvas);

    assert!(text.contains("✦ Mochi · Child"));
    assert!(text.contains("● ● ● ○ ○ ○"));
    assert!(text.contains("Gen 1"));
    assert!(text.contains("1 ▲ Meal"));
    assert!(text.contains("8 ♥ Pet"));
    assert!(text.contains("[H] Help"));
    assert!(text.contains("[Q] Quit"));
    assert!(text.contains("Hi! I'm glad you're here!"));

    // The main screen is a half-block pixel-art scene, not a numeric dashboard.
    let pixel_cells = pixel_cell_count(&canvas);
    assert!(pixel_cells > 1_200, "expected a full pixel scene");
    assert!(!text.contains("Satiety"));
    assert!(!text.contains("Discipline"));
    assert!(!text.contains("Weight"));
    assert!(!text.contains("RECENT"));
}

#[test]
fn night_scene_is_darker_than_day_scene() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    let day = render(&app, 80, 24);
    app.night = 1.0;
    let night = render(&app, 80, 24);
    let brightness = |canvas: &Canvas| {
        let mut total = 0.0_f64;
        let mut count = 0.0_f64;
        for cell in canvas.cells() {
            if let crossterm::style::Color::Rgb { r, g, b } = cell.bg {
                total += f64::from(r) + f64::from(g) + f64::from(b);
                count += 1.0;
            }
        }
        total / count.max(1.0)
    };
    assert!(brightness(&night) < brightness(&day));
}

#[test]
fn help_screen_lists_care_life_and_saving_rules() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('h'), 100);
    let canvas = render(&app, 80, 24);
    let text = screen_text(&canvas);

    assert!(text.contains("HOW TO PLAY"));
    assert!(text.contains("CARE"));
    assert!(text.contains("LIFE"));
    assert!(text.contains("SAVES"));
    assert!(text.contains("Press H, Esc or Enter to return."));
}

#[test]
fn help_screen_fits_the_minimum_terminal() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('h'), 100);
    let text = screen_text(&render(&app, MIN_WIDTH as u16, MIN_HEIGHT as u16));

    assert!(text.contains("SAVES"));
    assert!(text.contains("Press H, Esc or Enter to return."));
    assert!(!text.contains("Terminal too small"));
}

#[test]
fn confirm_dialog_draws_over_the_current_screen() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('q'), 100);
    let text = screen_text(&render(&app, 80, 24));

    assert!(text.contains("Quit Hatchwick?"));
    assert!(text.contains("Your progress will be saved."));
    assert!(text.contains("[Y] Save and quit"));
    assert!(text.contains("1 ▲ Meal"));
}

#[test]
fn mini_game_screen_shows_pixel_field_hud_and_help() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('3'), 100);
    let canvas = render(&app, 80, 24);
    let text = screen_text(&canvas);

    assert!(text.contains("CATCH THE STARS"));
    assert!(text.contains("Score 0"));
    assert!(text.contains("Time 18.0s"));
    assert!(text.contains("A / D or arrow keys to move"));
    assert!(text.contains("Fruit +2"));
    assert!(text.contains("Star +4"));
    assert!(text.contains("Rock -3"));
    let pixel_cells = pixel_cell_count(&canvas);
    assert!(pixel_cells > 1_200, "expected a pixel mini-game scene");
}

#[test]
fn dead_screen_shows_a_life_summary_and_next_generation() {
    let (_dir, store) = temp_store();
    let mut old = Game::new("Mochi", 3, 9);
    old.stage = Stage::Elder;
    old.species = Species::Spark;
    old.age = 200_000.0;
    old.alive = false;
    old.death = Some(DeathCause::OldAge);
    old.care_mistakes = 4;
    let app = loaded_app(&store, &old, 100);
    let text = screen_text(&render(&app, 80, 24));

    assert!(text.contains("Remembering Mochi"));
    assert!(text.contains("Cause: Old age"));
    assert!(text.contains("Care mistakes: 4"));
    assert!(text.contains("[N] Hatch generation 4"));
}

#[test]
fn recover_screen_offers_a_backup_when_one_exists() {
    let (_dir, store) = temp_store();
    store.save(&Game::new("First", 1, 1), 10).expect("save");
    store.save(&Game::new("Second", 2, 2), 20).expect("save");
    fs::write(store.path(), "garbage").expect("corrupt main");

    let app = App::new(store, 30, 1);
    let text = screen_text(&render(&app, 80, 24));

    assert!(text.contains("The save file could not be read."));
    assert!(text.contains("A valid backup from the previous save is available."));
    assert!(text.contains("[B] Restore backup"));
    assert!(text.contains("[N] Start a new pet"));
}

#[test]
fn recover_screen_without_backup_does_not_offer_restore() {
    let (_dir, store) = temp_store();
    fs::write(store.path(), "garbage").expect("corrupt main");

    let app = App::new(store, 30, 1);
    let text = screen_text(&render(&app, 80, 24));

    assert!(text.contains("No valid backup is available."));
    assert!(!text.contains("[B] Restore backup"));
    assert!(text.contains("[N] Start a new pet"));
}

#[test]
fn compact_main_layout_puts_four_actions_on_top_and_bottom() {
    let (_dir, store) = temp_store();
    let app = loaded_app(&store, &child_game(), 100);
    let canvas = render(&app, MIN_WIDTH as u16, MIN_HEIGHT as u16);
    let text = screen_text(&canvas);
    let lines: Vec<&str> = text.lines().collect();

    assert_eq!(canvas.cells().len(), 50 * 13);
    assert!(!text.contains("Terminal too small"));
    let top = lines[0];
    assert!(top.contains("1 ▲ Meal"));
    assert!(top.contains("2 ★ Treat"));
    assert!(top.contains("3 ♪ Play"));
    assert!(top.contains("4 ✿ Clean"));
    assert!(!top.contains("Sleep"));
    let bottom = lines[12];
    assert!(bottom.contains("5 ☾ Sleep"));
    assert!(bottom.contains("6 + Med"));
    assert!(bottom.contains("7 ↑ Train"));
    assert!(bottom.contains("8 ♥ Pet"));
    assert!(!bottom.contains("Meal"));
    assert!(text.contains("Mochi"));
    let pixel_cells = pixel_cell_count(&canvas);
    assert!(pixel_cells > 450, "expected the compact pixel scene");
}

#[test]
fn compact_screens_all_render_at_the_minimum_size() {
    let (_dir, store) = temp_store();

    let name_app = App::new(store.clone(), 100, 1);
    let name = screen_text(&render(&name_app, 50, 13));
    assert!(name.contains("HATCHWICK"));
    assert!(name.contains("Name your pet (Enter for Mochi):"));
    assert!(!name.contains("Terminal too small"));

    let mut active = loaded_app(&store, &child_game(), 100);
    press(&mut active, KeyCode::Char('h'), 100);
    let help = screen_text(&render(&active, 50, 13));
    assert!(help.contains("CARE"));
    assert!(help.contains("SAVES"));
    assert!(help.contains("Press H, Esc or Enter to return."));
    press(&mut active, KeyCode::Esc, 100);

    press(&mut active, KeyCode::Char('3'), 100);
    let mini = screen_text(&render(&active, 50, 13));
    assert!(mini.contains("CATCH THE STARS"));
    assert!(mini.contains("Score 0"));
    assert!(mini.contains("Fruit +2"));
    assert!(mini.contains("A/D Move"));
    press(&mut active, KeyCode::Esc, 100);

    let mut old = Game::new("Mochi", 3, 9);
    old.stage = Stage::Elder;
    old.species = Species::Spark;
    old.age = 200_000.0;
    old.alive = false;
    old.death = Some(DeathCause::OldAge);
    old.care_mistakes = 4;
    let dead_app = loaded_app(&store, &old, 100);
    let dead = screen_text(&render(&dead_app, 50, 13));
    assert!(dead.contains("Remembering Mochi"));
    assert!(dead.contains("Care mistakes: 4"));
    assert!(dead.contains("[N] Hatch generation 4"));
}

#[test]
fn compact_status_bar_temporarily_shows_the_latest_message() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('1'), 100);
    let message = app.messages().back().cloned().expect("action message");
    let text = screen_text(&render(&app, 50, 13));
    assert!(text.contains(&message));
}

#[test]
fn tiny_terminals_get_a_resize_message_instead_of_broken_layout() {
    let (_dir, store) = temp_store();
    let app = loaded_app(&store, &child_game(), 100);
    let canvas = render(&app, 40, 10);
    let text = screen_text(&canvas);

    assert_eq!(canvas.cells().len(), 40 * 10);
    assert!(text.contains("Terminal too small"));
    assert!(text.contains("Need at least 50 x 13 cells."));
    assert!(!text.contains("Satiety"));
}

#[test]
fn depot_and_battle_screens_render_at_all_sizes() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);

    press(&mut app, KeyCode::Char('d'), 100);
    assert_eq!(app.mode(), Mode::Depot);
    let item_name = app
        .game()
        .depot()
        .items()
        .next()
        .map(|(_, item)| item.name.clone())
        .expect("starter item");
    let canvas = render(&app, 80, 24);
    let text = screen_text(&canvas);
    assert!(text.contains("DEPOT"));
    assert!(text.contains(&item_name));
    assert!(text.contains("Aura:"));
    assert!(text.contains("WASD/Arrows Move"));
    assert!(text.contains("E Wear"));
    let compact = screen_text(&render(&app, 50, 13));
    assert!(compact.contains("DEPOT"));
    assert!(!compact.contains("Terminal too small"));
    press(&mut app, KeyCode::Esc, 100);

    press(&mut app, KeyCode::Char('b'), 100);
    assert_eq!(app.mode(), Mode::ConfirmBattle);
    let confirm = screen_text(&render(&app, 80, 24));
    assert!(confirm.contains("Enter the Delve?"));
    assert!(confirm.contains("[Y] Start battle"));
    press(&mut app, KeyCode::Char('y'), 100);
    assert_eq!(app.mode(), Mode::Battle);

    let canvas = render(&app, 80, 24);
    let text = screen_text(&canvas);
    assert!(text.contains("DELVE"));
    assert!(text.contains("ATK"));
    let pixel_cells = pixel_cell_count(&canvas);
    assert!(pixel_cells > 1_200, "expected a pixel battle map");
    let compact = screen_text(&render(&app, 50, 13));
    assert!(compact.contains("DELVE"));
    assert!(!compact.contains("Terminal too small"));

    // Finishing a run shows the result panel with generated loot.
    {
        let battle = app.battle.as_mut().expect("battle");
        battle.enemies.clear();
        battle.time = BATTLE_DURATION - 0.05;
    }
    app.tick(0.1, 100);
    assert_eq!(app.battle_loot.len(), 2);
    let loot_name = app.battle_loot[0].name.clone();
    let result = screen_text(&render(&app, 80, 24));
    assert!(result.contains("DELVE VICTORY!"));
    assert!(result.contains("Found in the Delve:"));
    assert!(result.contains(&loot_name));
    let result_compact = screen_text(&render(&app, 50, 13));
    assert!(result_compact.contains("DELVE VICTORY!"));
    assert!(!result_compact.contains("Terminal too small"));
    assert_eq!(app.game().depot().item_count(), 4);
    assert!(app.game().depot().item_count() <= DEPOT_SLOTS);
}

#[test]
fn hearth_scene_previews_worn_gear_on_the_character() {
    let (_dir, store) = temp_store();
    let mut plain = child_game();
    plain.depot = crate::game::Depot::empty();
    store.save(&plain, 100).expect("save plain");
    let plain_app = App::new(store.clone(), 100, 1);
    let plain_canvas = render(&plain_app, 80, 24);

    let mut geared = child_game();
    geared.depot = crate::game::Depot::starter(77);
    assert!(geared.depot.worn[0].is_some());
    assert!(geared.depot.worn[1].is_some());
    store.save(&geared, 100).expect("save geared");
    let geared_app = App::new(store.clone(), 100, 1);
    let geared_canvas = render(&geared_app, 80, 24);
    assert_ne!(plain_canvas.cells(), geared_canvas.cells());
}

#[test]
fn battle_renders_far_into_the_infinite_map() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('b'), 100);
    press(&mut app, KeyCode::Char('y'), 100);
    {
        let battle = app.battle.as_mut().expect("battle");
        battle.enemies.clear();
        battle.player_x = 50_000.0;
        battle.player_y = -40_000.0;
    }
    let text = screen_text(&render(&app, 80, 24));
    assert!(text.contains("DELVE"));
    let compact = screen_text(&render(&app, 50, 13));
    assert!(compact.contains("DELVE"));
    assert!(!compact.contains("Terminal too small"));
}

#[test]
fn studio_screen_shows_3d_view_and_mouse_controls() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);
    press(&mut app, KeyCode::Char('v'), 100);
    let canvas = render(&app, 80, 24);
    let text = screen_text(&canvas);
    assert!(text.contains("HATCHWICK · 3D STUDIO"));
    assert!(text.contains("Rotate"));
    assert!(text.contains("Zoom"));
    assert!(text.contains("[V] Back"));
    let painted = canvas
        .cells()
        .iter()
        .filter(|cell| cell.ch != ' ' && matches!(cell.bg, crossterm::style::Color::Rgb { .. }))
        .count();
    assert!(painted > 1_200, "expected the full 3D viewport");

    let compact = screen_text(&render(&app, 50, 13));
    assert!(compact.contains("3D STUDIO"));
    assert!(!compact.contains("Terminal too small"));
}

#[test]
fn resolution_switch_applies_to_every_2d_scene_and_the_3d_studio() {
    let (_dir, store) = temp_store();
    let mut app = loaded_app(&store, &child_game(), 100);

    let hd = render_with_mode(&app, 80, 24, crate::engine::PixelMode::Quadrant);
    let half = render_with_mode(&app, 80, 24, crate::engine::PixelMode::HalfBlock);
    let quadrant_only = |canvas: &Canvas| {
        canvas
            .cells()
            .iter()
            .filter(|cell| "▘▝▖▗▚▞▛▜▙▟▌▐▄█".contains(cell.ch))
            .count()
    };
    let half_blocks = |canvas: &Canvas| {
        canvas
            .cells()
            .iter()
            .filter(|cell| cell.ch == '▀' && matches!(cell.bg, crossterm::style::Color::Rgb { .. }))
            .count()
    };
    assert!(
        quadrant_only(&hd) > 30,
        "HD main scene should use quadrants"
    );
    assert!(
        half_blocks(&half) > 1_200,
        "half-block main scene should render"
    );

    press(&mut app, KeyCode::Char('v'), 100);
    assert_eq!(app.mode(), Mode::Studio);
    let hd_studio = render_with_mode(&app, 80, 24, crate::engine::PixelMode::Quadrant);
    let half_studio = render_with_mode(&app, 80, 24, crate::engine::PixelMode::HalfBlock);
    assert!(
        quadrant_only(&hd_studio) > 80,
        "HD Studio should use quadrants"
    );
    assert!(
        half_blocks(&half_studio) > 1_200,
        "half-block Studio should render"
    );
}
