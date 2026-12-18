use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::*;
use crate::engine::Camera;
use crate::game::{DeathCause, Species, Stage};
use crate::store::{LoadOutcome, Saved, Store};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn temp_store() -> (TempDir, Store) {
    let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = env::temp_dir().join(format!("hatchwick-app-test-{}-{id}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    let store = Store::new(dir.join("save.txt"));
    (TempDir(dir), store)
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn press(app: &mut App, code: KeyCode, now: u64) {
    app.handle_key(key(code), now);
}

fn press_ctrl_c(app: &mut App, now: u64) {
    app.handle_key(
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
        now,
    );
}

fn type_text(app: &mut App, text: &str, now: u64) {
    for ch in text.chars() {
        press(app, KeyCode::Char(ch), now);
    }
}

fn load(store: &Store) -> Saved {
    match store.load() {
        LoadOutcome::Loaded(saved) => saved,
        other => panic!("expected a loaded save, got {other:?}"),
    }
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

fn full_child() -> Game {
    let mut game = child_game();
    game.satiety = 100.0;
    game.happiness = 100.0;
    game.energy = 100.0;
    game.hygiene = 100.0;
    game
}

#[test]
fn first_run_asks_for_a_name_and_saves_the_new_pet() {
    let (_dir, store) = temp_store();
    let now = 1_000;
    let mut app = App::new(store.clone(), now, 7);

    assert_eq!(app.mode(), Mode::NameEntry);
    assert!(!app.has_game);
    assert_eq!(app.name_generation, 1);

    type_text(&mut app, "Mochi", now);
    press(&mut app, KeyCode::Enter, now);

    assert_eq!(app.mode(), Mode::Active);
    assert!(app.has_game);
    assert_eq!(app.game().name, "Mochi");
    assert_eq!(app.game().generation, 1);
    assert_eq!(app.game().stage, Stage::Egg);

    let saved = load(&store);
    assert_eq!(saved.saved_at, now);
    assert_eq!(&saved.game, app.game());
}

#[test]
fn name_entry_defaults_and_filters_input() {
    let (_dir, store) = temp_store();
    let mut app = App::new(store.clone(), 10, 1);
    type_text(&mut app, "Ab!c", 10);
    assert_eq!(app.name_input, "Abc");
    press(&mut app, KeyCode::Backspace, 10);
    assert_eq!(app.name_input, "Ab");
    press(&mut app, KeyCode::Enter, 10);
    assert_eq!(app.game().name, "Ab");

    let (_dir2, store2) = temp_store();
    let mut default_app = App::new(store2.clone(), 10, 1);
    type_text(&mut default_app, "   ", 10);
    press(&mut default_app, KeyCode::Enter, 10);
    assert_eq!(default_app.game().name, "Mochi");
}

#[test]
fn name_entry_limits_length() {
    let (_dir, store) = temp_store();
    let mut app = App::new(store, 10, 1);
    type_text(&mut app, "abcdefghijklmnop", 10);
    assert_eq!(app.name_input, "abcdefghijkl");
    assert_eq!(app.name_input.chars().count(), 12);
}

#[test]
fn loading_applies_time_away_and_resaves_the_clock() {
    let (_dir, store) = temp_store();
    store.save(&Game::new("Mochi", 2, 5), 100).expect("save");

    let now = 100 + 3_600;
    let app = App::new(store.clone(), now, 99);

    assert_eq!(app.mode(), Mode::Active);
    assert_eq!(app.game().name, "Mochi");
    assert_eq!(app.game().generation, 2);
    assert_eq!(app.game().stage, Stage::Teen);
    assert!((app.game().age - 3_600.0).abs() < 0.01);
    assert!(app.game().alive);
    assert!(app.messages().iter().any(|m| m.contains("Welcome back")));

    let saved = load(&store);
    assert_eq!(saved.saved_at, now);
    assert_eq!(saved.game.name, app.game().name);
    assert_eq!(saved.game.stage, app.game().stage);
    assert!((saved.game.age - app.game().age).abs() < 0.01);
    assert!(saved.game.alive);
}

#[test]
fn loading_a_dead_pet_opens_the_legacy_screen() {
    let (_dir, store) = temp_store();
    let mut old = Game::new("Mochi", 1, 5);
    old.stage = Stage::Elder;
    old.species = Species::Spark;
    old.age = 200_000.0;
    old.alive = false;
    old.death = Some(DeathCause::OldAge);
    store.save(&old, 100).expect("save");

    let mut app = App::new(store.clone(), 100, 1);
    assert_eq!(app.mode(), Mode::Dead);

    press(&mut app, KeyCode::Char('n'), 100);
    assert_eq!(app.mode(), Mode::NameEntry);
    assert_eq!(app.name_generation, 2);
    type_text(&mut app, "Pip", 100);
    press(&mut app, KeyCode::Enter, 100);

    assert_eq!(app.mode(), Mode::Active);
    assert_eq!(app.game().name, "Pip");
    assert_eq!(app.game().generation, 2);
    assert_eq!(app.game().stage, Stage::Egg);
    assert_eq!(load(&store).game.name, "Pip");
}

#[test]
fn corrupt_save_can_restore_the_backup() {
    let (_dir, store) = temp_store();
    store.save(&Game::new("First", 1, 1), 10).expect("save");
    store.save(&Game::new("Second", 2, 2), 20).expect("save");
    fs::write(store.path(), "garbage").expect("corrupt main");

    let now = 25;
    let mut app = App::new(store.clone(), now, 1);
    assert_eq!(app.mode(), Mode::Recover);
    assert!(!app.has_game);
    assert!(app.recovery_message.contains("missing header"));
    assert_eq!(
        app.recovery_backup
            .as_ref()
            .map(|saved| saved.game.name.as_str()),
        Some("First")
    );

    press(&mut app, KeyCode::Char('b'), now);
    assert_eq!(app.mode(), Mode::Active);
    assert_eq!(app.game().name, "First");
    assert!(app.has_game);
    assert_eq!(
        app.messages().front().map(String::as_str),
        Some("Backup restored.")
    );
    assert!(app.messages().iter().any(|m| m.contains("Welcome back")));

    let saved = load(&store);
    assert_eq!(saved.game.name, "First");
    assert_eq!(saved.saved_at, now);
}

#[test]
fn corrupt_save_can_start_a_new_generation() {
    let (_dir, store) = temp_store();
    store.save(&Game::new("First", 4, 1), 10).expect("save");
    store.save(&Game::new("Second", 5, 2), 20).expect("save");
    fs::write(store.path(), "garbage").expect("corrupt main");

    let mut app = App::new(store.clone(), 30, 1);
    assert_eq!(app.mode(), Mode::Recover);
    press(&mut app, KeyCode::Char('n'), 30);
    assert_eq!(app.mode(), Mode::NameEntry);
    assert_eq!(app.name_generation, 5);
    assert!(!app.has_game);

    type_text(&mut app, "New", 30);
    press(&mut app, KeyCode::Enter, 30);
    assert_eq!(app.game().name, "New");
    assert_eq!(app.game().generation, 5);
    assert_eq!(load(&store).game.name, "New");
}

#[test]
fn corruption_without_backup_offers_only_a_new_pet_or_quit() {
    let (_dir, store) = temp_store();
    fs::write(store.path(), "garbage").expect("corrupt main");

    let mut app = App::new(store.clone(), 30, 1);
    assert_eq!(app.mode(), Mode::Recover);
    assert!(app.recovery_backup.is_none());
    press(&mut app, KeyCode::Char('b'), 30);
    assert_eq!(app.mode(), Mode::Recover);

    press(&mut app, KeyCode::Char('n'), 30);
    assert_eq!(app.mode(), Mode::NameEntry);
    assert_eq!(app.name_generation, 1);
    assert_eq!(fs::read_to_string(store.path()).unwrap(), "garbage");

    let mut quitting = App::new(store.clone(), 30, 1);
    press(&mut quitting, KeyCode::Char('q'), 30);
    assert!(quitting.should_quit);
    assert_eq!(fs::read_to_string(store.path()).unwrap(), "garbage");
}

#[test]
fn active_keys_drive_actions_screens_and_quit() {
    let (_dir, store) = temp_store();
    store.save(&child_game(), 100).expect("save");
    let now = 100;
    let mut app = App::new(store.clone(), now, 1);
    assert_eq!(app.mode(), Mode::Active);

    press(&mut app, KeyCode::Char('1'), now);
    assert!((app.game().satiety - 88.0).abs() < 0.001);
    assert!((load(&store).game.satiety - 88.0).abs() < 0.001);

    press(&mut app, KeyCode::Char('3'), now);
    assert_eq!(app.mode(), Mode::MiniGame);
    assert!(app.mini().is_some());
    press(&mut app, KeyCode::Esc, now);
    assert_eq!(app.mode(), Mode::Active);
    assert!(app.mini().is_none());
    assert!((app.game().energy - 86.0).abs() < 0.001);

    press(&mut app, KeyCode::Char('h'), now);
    assert_eq!(app.mode(), Mode::Help);
    press(&mut app, KeyCode::Esc, now);
    assert_eq!(app.mode(), Mode::Active);

    press(&mut app, KeyCode::Char('q'), now);
    assert_eq!(app.mode(), Mode::ConfirmQuit);
    press(&mut app, KeyCode::Char('n'), now);
    assert_eq!(app.mode(), Mode::Active);
    assert!(!app.should_quit);

    press(&mut app, KeyCode::Char('s'), now);
    assert_eq!(
        app.messages().back().map(String::as_str),
        Some("Game saved.")
    );

    press_ctrl_c(&mut app, now);
    assert_eq!(app.mode(), Mode::ConfirmQuit);
    press(&mut app, KeyCode::Char('y'), now);
    assert!(app.should_quit);
    assert!(app.exit_warning().is_none());
}

#[test]
fn finishing_the_mini_game_pays_out_and_saves() {
    let (_dir, store) = temp_store();
    store.save(&child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('3'), 100);
    assert_eq!(app.mode(), Mode::MiniGame);

    for _ in 0..100 {
        if app.mode() != Mode::MiniGame {
            break;
        }
        app.tick(0.25, 100);
    }

    assert_eq!(app.mode(), Mode::Active);
    assert!(app.mini().is_none());
    assert!(app.messages().iter().any(|m| m.contains("loved the game")));
    assert!((app.game().energy - 78.0).abs() < 0.001);
    assert!((app.game().satiety - 55.0).abs() < 0.001);
    assert_eq!(app.game().age, 1_800.0);
    assert_eq!(&load(&store).game, app.game());
}

#[test]
fn time_away_closes_modals_and_aborts_a_mini_game() {
    let (_dir, store) = temp_store();
    store.save(&full_child(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('3'), 100);
    app.tick(0.5, 100);
    assert_eq!(app.mode(), Mode::MiniGame);

    app.tick_away(3_600.0, 3_700);
    assert_eq!(app.mode(), Mode::Active);
    assert!(app.mini().is_none());
    assert!(
        app.messages()
            .iter()
            .any(|m| m.contains("stopped the game"))
    );
    assert!(app.messages().iter().any(|m| m.contains("Welcome back")));
    assert_eq!(app.game().stage, Stage::Teen);
    assert!((app.game().age - 5_400.0).abs() < 0.01);
    assert_eq!(load(&store).saved_at, 3_700);
}

#[test]
fn help_does_not_pause_the_pet_and_death_still_takes_over() {
    let (_dir, store) = temp_store();
    let mut game = full_child();
    game.satiety = 0.0;
    game.health = 0.5;
    store.save(&game, 100).expect("save");

    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('h'), 100);
    assert_eq!(app.mode(), Mode::Help);
    app.tick(20.0, 100);
    assert_eq!(app.mode(), Mode::Dead);
    assert!(!app.game().alive);
    let saved = load(&store);
    assert!(!saved.game.alive);
    assert_eq!(saved.game.death, Some(DeathCause::Neglect));

    press(&mut app, KeyCode::Char('n'), 100);
    assert_eq!(app.mode(), Mode::NameEntry);
    assert_eq!(app.name_generation, 2);
}

#[test]
fn autosave_runs_after_thirty_seconds() {
    let (_dir, store) = temp_store();
    store.save(&full_child(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);

    app.tick(AUTOSAVE_SECS, 200);
    assert_eq!(load(&store).saved_at, 200);
}

#[test]
fn quitting_from_the_first_name_screen_never_writes_a_placeholder() {
    let (_dir, store) = temp_store();
    let mut app = App::new(store.clone(), 10, 1);
    press_ctrl_c(&mut app, 10);
    assert_eq!(app.mode(), Mode::ConfirmQuit);
    press(&mut app, KeyCode::Char('n'), 10);
    assert_eq!(app.mode(), Mode::NameEntry);

    press_ctrl_c(&mut app, 10);
    press(&mut app, KeyCode::Char('y'), 10);
    assert!(app.should_quit);
    assert!(matches!(store.load(), LoadOutcome::Missing));
}

#[test]
fn battle_requires_confirmation_and_can_be_fled() {
    let (_dir, store) = temp_store();
    store.save(&child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);

    press(&mut app, KeyCode::Char('b'), 100);
    assert_eq!(app.mode(), Mode::ConfirmBattle);
    press(&mut app, KeyCode::Char('n'), 100);
    assert_eq!(app.mode(), Mode::Active);

    press(&mut app, KeyCode::Char('b'), 100);
    press(&mut app, KeyCode::Char('y'), 100);
    assert_eq!(app.mode(), Mode::Battle);
    assert!(app.battle().is_some());

    app.tick(0.2, 100);
    assert!(app.mode() == Mode::Battle);
    press(&mut app, KeyCode::Esc, 100);
    assert_eq!(app.mode(), Mode::Active);
    assert!(app.battle().is_none());
    assert!(app.messages().iter().any(|m| m.contains("fled the Delve")));
}

#[test]
fn battle_victory_awards_generated_loot_and_saves() {
    use crate::game::battle::BATTLE_DURATION;

    let (_dir, store) = temp_store();
    store.save(&child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('b'), 100);
    press(&mut app, KeyCode::Char('y'), 100);
    let before_items = app.game().depot().item_count();
    {
        let battle = app.battle.as_mut().expect("battle");
        battle.enemies.clear();
        battle.time = BATTLE_DURATION - 0.05;
    }
    app.tick(0.1, 100);
    assert_eq!(app.mode(), Mode::Battle);
    assert!(app.battle.as_ref().expect("battle").finished());
    assert_eq!(app.game().depot().item_count(), before_items + 2);
    assert_eq!(app.battle_loot.len(), 2);
    assert!(
        app.battle_loot.iter().all(|item| !item.name.is_empty()),
        "generated loot should have names and appearances"
    );
    let saved = load(&store);
    assert_eq!(&saved.game, app.game());
    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(app.mode(), Mode::Active);
    assert!(app.battle().is_none());
}

#[test]
fn depot_swap_moves_items_and_changes_adjacency_bonus() {
    use crate::game::items::{
        Depot, Item, ItemKind as GearKind, Rarity, StatKind, Synergy, SynergyTarget,
    };

    let (_dir, store) = temp_store();
    let mut game = child_game();
    game.depot = Depot::empty();
    let weapon = Item::from_parts(8, GearKind::Weapon, Rarity::Common);
    let mut booster = Item::from_parts(7, GearKind::Decor, Rarity::Common);
    booster.synergy = Synergy {
        stat: StatKind::Attack,
        amount: 4,
        target: SynergyTarget::Weapons,
    };
    let base_attack = weapon.stats.attack;
    game.depot.slots[5] = Some(weapon);
    game.depot.slots[6] = Some(booster);
    assert_eq!(
        game.battle_stats().attack,
        game.character.stats.attack + base_attack + 4
    );
    store.save(&game, 100).expect("save");

    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('d'), 100);
    assert_eq!(app.mode(), Mode::Depot);
    assert_eq!(app.depot_cursor, 5);
    press(&mut app, KeyCode::Right, 100);
    assert_eq!(app.depot_cursor, 6);
    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(app.depot_held, Some(6));
    // Move the booster to a far corner: the weapon loses the aura.
    press(&mut app, KeyCode::Down, 100);
    press(&mut app, KeyCode::Down, 100);
    press(&mut app, KeyCode::Left, 100);
    assert_eq!(app.depot_cursor, 9);
    press(&mut app, KeyCode::Enter, 100);
    assert_eq!(app.depot_held, None);
    assert!(app.game().depot().get(9).is_some());
    assert!(app.game().depot().get(6).is_none());
    assert_eq!(
        app.game().battle_stats().attack,
        game.character.stats.attack + base_attack
    );
    assert_eq!(&load(&store).game, app.game());

    // Discard removes the selected item and persists.
    press(&mut app, KeyCode::Char('x'), 100);
    assert!(app.game().depot().get(9).is_none());
    assert_eq!(&load(&store).game, app.game());
    press(&mut app, KeyCode::Esc, 100);
    assert_eq!(app.mode(), Mode::Active);
}

#[test]
fn holding_a_direction_moves_the_mini_basket_until_release() {
    use crossterm::event::{KeyEventKind, KeyEventState};

    let (_dir, store) = temp_store();
    store.save(&child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('3'), 100);
    assert_eq!(app.mode(), Mode::MiniGame);
    let start = app.mini().expect("mini").player;

    app.handle_key(key(KeyCode::Left), 100);
    for _ in 0..8 {
        app.tick(0.05, 100);
    }
    let moved = app.mini().expect("mini").player;
    assert!(moved < start, "holding left should move continuously");

    app.handle_key(
        KeyEvent {
            code: KeyCode::Left,
            modifiers: KeyModifiers::NONE,
            kind: KeyEventKind::Release,
            state: KeyEventState::NONE,
        },
        100,
    );
    for _ in 0..8 {
        app.tick(0.05, 100);
    }
    assert_eq!(app.mini().expect("mini").player, moved);
}

#[test]
fn battle_responds_to_held_movement_keys() {
    use crossterm::event::{KeyEventKind, KeyEventState};

    let (_dir, store) = temp_store();
    store.save(&child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('b'), 100);
    press(&mut app, KeyCode::Char('y'), 100);
    let start_x = app.battle().expect("battle").player_x;
    app.handle_key(key(KeyCode::Char('d')), 100);
    for _ in 0..6 {
        app.tick(0.05, 100);
    }
    let moved_x = app.battle().expect("battle").player_x;
    assert!(moved_x > start_x, "holding D should move the player");
    app.handle_key(
        KeyEvent {
            code: KeyCode::Char('d'),
            modifiers: KeyModifiers::NONE,
            kind: KeyEventKind::Release,
            state: KeyEventState::NONE,
        },
        100,
    );
    for _ in 0..6 {
        app.tick(0.05, 100);
    }
    assert!((app.battle().expect("battle").player_x - moved_x).abs() < 0.001);
}

#[test]
fn legacy_terminals_can_tap_the_mini_basket_once() {
    let (_dir, store) = temp_store();
    store.save(&child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    app.set_reliable_release(false);
    press(&mut app, KeyCode::Char('3'), 100);
    let start = app.mini().expect("mini").player;
    // A fresh press moves exactly one column on a terminal without key-up.
    app.handle_key(key(KeyCode::Left), 100);
    assert_eq!(app.mini().expect("mini").player, start - 1);
    for _ in 0..10 {
        app.tick(0.05, 100);
    }
    assert_eq!(app.mini().expect("mini").player, start - 1);
    // When auto-repeat presses arrive, movement continues smoothly.
    for _ in 0..2 {
        app.handle_key(key(KeyCode::Left), 100);
    }
    for _ in 0..8 {
        app.tick(0.05, 100);
    }
    assert!(app.mini().expect("mini").player < start - 1);
}

#[test]
fn battle_direction_changes_immediately_on_legacy_terminals() {
    let (_dir, store) = temp_store();
    store.save(&child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    app.set_reliable_release(false);
    press(&mut app, KeyCode::Char('b'), 100);
    press(&mut app, KeyCode::Char('y'), 100);
    let start_x = app.battle().expect("battle").player_x;

    app.handle_key(key(KeyCode::Char('d')), 100);
    for _ in 0..10 {
        app.tick(0.05, 100);
    }
    let right_x = app.battle().expect("battle").player_x;
    assert!(
        right_x - start_x > 4.0,
        "fresh press should move continuously"
    );

    // No release event: pressing the opposite direction must take over at once.
    app.handle_key(key(KeyCode::Char('a')), 100);
    for _ in 0..4 {
        app.tick(0.05, 100);
    }
    let left_x = app.battle().expect("battle").player_x;
    assert!(
        left_x < right_x - 1.0,
        "new direction should win immediately"
    );
}

#[test]
fn depot_e_key_wears_and_removes_gear_and_saves() {
    let (_dir, store) = temp_store();
    store.save(&child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('d'), 100);
    assert_eq!(app.mode(), Mode::Depot);
    let cursor = app.depot_cursor;
    assert!(app.game().depot().worn_slot_of(cursor).is_some());
    press(&mut app, KeyCode::Char('e'), 100);
    assert!(app.game().depot().worn_slot_of(cursor).is_none());
    assert!(app.depot_message.contains("Took off"));
    assert_eq!(&load(&store).game, app.game());
    press(&mut app, KeyCode::Char('e'), 100);
    assert!(app.game().depot().worn_slot_of(cursor).is_some());
    assert!(app.depot_message.contains("Wore"));
    assert_eq!(&load(&store).game, app.game());
}

#[test]
fn battle_with_release_events_supports_diagonal_movement() {
    let (_dir, store) = temp_store();
    store.save(&child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    app.set_reliable_release(true);
    press(&mut app, KeyCode::Char('b'), 100);
    press(&mut app, KeyCode::Char('y'), 100);
    let (start_x, start_y) = {
        let b = app.battle().expect("battle");
        (b.player_x, b.player_y)
    };
    app.handle_key(key(KeyCode::Char('d')), 100);
    app.handle_key(key(KeyCode::Char('w')), 100);
    for _ in 0..5 {
        app.tick(0.05, 100);
    }
    let b = app.battle().expect("battle");
    assert!(b.player_x > start_x, "right component missing");
    assert!(b.player_y < start_y, "up component missing");
}

#[test]
fn legacy_terminals_replace_direction_without_ghost_orthogonal_hold() {
    let (_dir, store) = temp_store();
    store.save(&child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    app.set_reliable_release(false);
    press(&mut app, KeyCode::Char('b'), 100);
    press(&mut app, KeyCode::Char('y'), 100);
    let (start_x, start_y) = {
        let b = app.battle().expect("battle");
        (b.player_x, b.player_y)
    };
    app.handle_key(key(KeyCode::Char('d')), 100);
    app.handle_key(key(KeyCode::Char('w')), 100);
    for _ in 0..5 {
        app.tick(0.05, 100);
    }
    let b = app.battle().expect("battle");
    assert!(
        (b.player_x - start_x).abs() < 1e-6,
        "stale right hold ghosted after switching to up"
    );
    assert!(b.player_y < start_y);
    let after_up_y = b.player_y;
    app.handle_key(key(KeyCode::Char('d')), 100);
    for _ in 0..5 {
        app.tick(0.05, 100);
    }
    let b = app.battle().expect("battle");
    assert!(
        b.player_x > start_x,
        "new right direction should move at full speed"
    );
    assert!(
        (b.player_y - after_up_y).abs() < 1e-6,
        "stale up hold ghosted after switching to right"
    );
}

#[test]
fn battle_result_age_advances_for_loot_animation() {
    use crate::game::battle::BATTLE_DURATION;

    let (_dir, store) = temp_store();
    store.save(&child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('b'), 100);
    press(&mut app, KeyCode::Char('y'), 100);
    {
        let battle = app.battle.as_mut().expect("battle");
        battle.enemies.clear();
        battle.time = BATTLE_DURATION - 0.05;
    }
    app.tick(0.1, 100);
    let first = app.battle_result_age;
    assert!(first > 0.0);
    app.tick(0.2, 100);
    assert!(app.battle_result_age > first);
}

fn mouse(kind: crossterm::event::MouseEventKind, column: u16, row: u16) -> MouseEvent {
    MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }
}

#[test]
fn studio_opens_from_hearth_and_mouse_drag_orbits_the_camera() {
    let (_dir, store) = temp_store();
    store.save(&child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('v'), 100);
    assert_eq!(app.mode(), Mode::Studio);

    let start_yaw = app.studio.camera.yaw;
    let start_distance = app.studio.camera.distance;
    app.handle_mouse(
        mouse(
            crossterm::event::MouseEventKind::Down(MouseButton::Left),
            10,
            10,
        ),
        80,
        24,
        100,
    );
    app.handle_mouse(
        mouse(
            crossterm::event::MouseEventKind::Drag(MouseButton::Left),
            40,
            16,
        ),
        80,
        24,
        100,
    );
    app.handle_mouse(
        mouse(
            crossterm::event::MouseEventKind::Up(MouseButton::Left),
            40,
            16,
        ),
        80,
        24,
        100,
    );
    assert!(app.studio.camera.yaw < start_yaw);
    app.handle_mouse(
        mouse(crossterm::event::MouseEventKind::ScrollUp, 40, 16),
        80,
        24,
        100,
    );
    assert!(app.studio.camera.distance < start_distance);

    press(&mut app, KeyCode::Char('r'), 100);
    assert!((app.studio.camera.yaw - Camera::default().yaw).abs() < 1e-6);
    press(&mut app, KeyCode::Esc, 100);
    assert_eq!(app.mode(), Mode::Active);
}

#[test]
fn clicking_hearth_action_bars_applies_care_actions() {
    let (_dir, store) = temp_store();
    store.save(&child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    let before = app.game().satiety;
    app.handle_mouse(
        mouse(
            crossterm::event::MouseEventKind::Down(MouseButton::Left),
            0,
            0,
        ),
        80,
        24,
        100,
    );
    assert!(app.game().satiety > before);
    let before_bond = app.game().bond;
    app.handle_mouse(
        mouse(
            crossterm::event::MouseEventKind::Down(MouseButton::Left),
            79,
            22,
        ),
        80,
        24,
        100,
    );
    assert!(app.game().bond > before_bond);
}

#[test]
fn clicking_in_the_delve_sets_a_world_move_target() {
    let (_dir, store) = temp_store();
    store.save(&child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('b'), 100);
    press(&mut app, KeyCode::Char('y'), 100);
    let (start_x, start_y) = {
        let battle = app.battle().expect("battle");
        (battle.player_x, battle.player_y)
    };
    app.handle_mouse(
        mouse(
            crossterm::event::MouseEventKind::Down(MouseButton::Left),
            60,
            10,
        ),
        80,
        24,
        100,
    );
    let (tx, ty) = app.battle().expect("battle").move_target.expect("target");
    // cam_x = player_x - 40, cam_y = player_y - 22; cell (60, 9 rows below HUD)
    let expected_x = start_x - 40.0 + 60.5;
    let expected_y = start_y - 22.0 + 9.0 * 2.0 + 1.0;
    assert!((tx - expected_x).abs() < 1e-6);
    assert!((ty - expected_y).abs() < 1e-6);

    for _ in 0..20 {
        app.tick(0.05, 100);
    }
    let battle = app.battle().expect("battle");
    assert!(battle.player_x > start_x + 1.0);
    // Keyboard input overrides click-to-move.
    app.handle_key(key(KeyCode::Char('a')), 100);
    app.tick(0.05, 100);
    assert!(app.battle().expect("battle").move_target.is_none());
}

#[test]
fn battle_keeps_orthogonal_holds_independent() {
    use crossterm::event::{KeyEventKind, KeyEventState};

    let (_dir, store) = temp_store();
    store.save(&child_game(), 100).expect("save");
    let mut app = App::new(store.clone(), 100, 1);
    press(&mut app, KeyCode::Char('b'), 100);
    press(&mut app, KeyCode::Char('y'), 100);
    let release = |code| KeyEvent {
        code,
        modifiers: KeyModifiers::NONE,
        kind: KeyEventKind::Release,
        state: KeyEventState::NONE,
    };

    app.handle_key(key(KeyCode::Char('d')), 100);
    app.tick(0.05, 100);
    let x1 = app.battle().expect("battle").player_x;
    let y1 = app.battle().expect("battle").player_y;

    app.handle_key(key(KeyCode::Char('w')), 100);
    app.tick(0.05, 100);
    let x2 = app.battle().expect("battle").player_x;
    let y2 = app.battle().expect("battle").player_y;
    assert!(x2 > x1, "D should keep moving while W is also held");
    assert!(y2 < y1, "W should move while D is held");

    app.handle_key(release(KeyCode::Char('d')), 100);
    app.tick(0.05, 100);
    let x3 = app.battle().expect("battle").player_x;
    let y3 = app.battle().expect("battle").player_y;
    assert!((x3 - x2).abs() < 1e-6, "releasing D should stop X");
    assert!(y3 < y2, "releasing D should keep W moving");

    app.handle_key(release(KeyCode::Char('w')), 100);
    app.tick(0.05, 100);
    let battle = app.battle().expect("battle");
    assert!((battle.player_x - x3).abs() < 1e-6);
    assert!((battle.player_y - y3).abs() < 1e-6);
}
