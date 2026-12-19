use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use super::*;
use crate::game::Game;

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn temp_store() -> (TempDir, Store) {
    let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = env::temp_dir().join(format!("termagotchi-test-{}-{id}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    let store = Store::new(dir.join("save.txt"));
    (TempDir(dir), store)
}

fn sample_game() -> Game {
    let mut game = Game::new("Mo chi-2", 3, 99);
    game.stage = Stage::Adult;
    game.species = Species::Spark;
    game.age = 20_000.0;
    game.satiety = 42.5;
    game.happiness = 51.25;
    game.energy = 63.125;
    game.hygiene = 77.5;
    game.health = 88.0;
    game.bond = 12.5;
    game.discipline = 60.0;
    game.weight = 9.75;
    game.illness = 12.0;
    game.sick = false;
    game.care_mistakes = 1;
    game.neglect_secs = 7.5;
    game.asleep = false;
    game.alive = true;
    game.death = None;
    game.cooldowns = [3.0, 0.0, 7.5, 2.0];
    game.rng.next_u64();
    game
}

fn loaded(store: &Store) -> Saved {
    match store.load() {
        LoadOutcome::Loaded(saved) => saved,
        other => panic!("expected a loaded save, got {other:?}"),
    }
}

fn backup_text(store: &Store) -> String {
    fs::read_to_string(store.with_suffix(".bak")).expect("read backup")
}

fn reseal(body: String) -> String {
    format!("TERMAGOTCHI 2 {:016x}\n{body}", checksum(body.as_bytes()))
}

fn legacy_v1(game: &Game, saved_at: u64) -> String {
    let text = encode(game, saved_at);
    let (_, body) = text.split_once('\n').expect("header");
    let legacy_body = format!("{body}depot=ignored\n");
    format!(
        "HATCHWICK 1 {:016x}\n{legacy_body}",
        checksum(legacy_body.as_bytes())
    )
}

#[test]
fn missing_save_is_reported() {
    let (_dir, store) = temp_store();
    assert!(matches!(store.load(), LoadOutcome::Missing));
}

#[test]
fn save_round_trip_keeps_every_field() {
    let (_dir, store) = temp_store();
    let game = sample_game();
    store.save(&game, 1_234).expect("save");

    let saved = loaded(&store);
    assert_eq!(saved.saved_at, 1_234);
    assert_eq!(saved.game, game);
    assert!(
        fs::read_to_string(store.path())
            .expect("read save")
            .starts_with("TERMAGOTCHI 2 ")
    );
}

#[test]
fn dead_pet_round_trips() {
    let (_dir, store) = temp_store();
    let mut game = sample_game();
    game.stage = Stage::Elder;
    game.age = 200_000.0;
    game.alive = false;
    game.death = Some(DeathCause::OldAge);
    store.save(&game, 50).expect("save");

    assert_eq!(loaded(&store).game, game);
}

#[test]
fn new_save_rotates_the_previous_valid_file_into_backup() {
    let (_dir, store) = temp_store();
    let first = Game::new("First", 1, 1);
    let second = Game::new("Second", 2, 2);

    store.save(&first, 10).expect("first save");
    store.save(&second, 20).expect("second save");

    let current = loaded(&store);
    assert_eq!(current.game.name, "Second");
    assert_eq!(current.saved_at, 20);
    let backup = decode(&backup_text(&store)).expect("backup decodes");
    assert_eq!(backup.game.name, "First");
    assert_eq!(backup.saved_at, 10);
}

#[test]
fn corrupt_main_offers_the_backup() {
    let (_dir, store) = temp_store();
    let first = Game::new("First", 1, 1);
    store.save(&first, 10).expect("first save");
    store
        .save(&Game::new("Second", 2, 2), 20)
        .expect("second save");
    fs::write(store.path(), "not a save file\n").expect("corrupt main");

    match store.load() {
        LoadOutcome::Corrupt { message, backup } => {
            assert!(message.contains("not a Termagotchi save"), "{message}");
            assert_eq!(backup.expect("backup available").game, first);
        }
        other => panic!("expected corruption, got {other:?}"),
    }
}

#[test]
fn corrupt_main_without_backup_is_still_reported() {
    let (_dir, store) = temp_store();
    fs::write(store.path(), "garbage").expect("write corrupt save");

    match store.load() {
        LoadOutcome::Corrupt { backup, .. } => assert!(backup.is_none()),
        other => panic!("expected corruption, got {other:?}"),
    }
}

#[test]
fn saving_over_corruption_never_replaces_a_good_backup() {
    let (_dir, store) = temp_store();
    store.save(&Game::new("First", 1, 1), 10).expect("save");
    store.save(&Game::new("Second", 2, 2), 20).expect("save");
    fs::write(store.path(), "garbage").expect("corrupt main");

    store.save(&Game::new("Third", 3, 3), 30).expect("save");
    assert_eq!(loaded(&store).game.name, "Third");
    let backup = decode(&backup_text(&store)).expect("backup decodes");
    assert_eq!(backup.game.name, "First");
}

#[test]
fn tampering_is_caught_by_the_checksum() {
    let game = sample_game();
    let text = encode(&game, 5).replace("satiety=42.5000", "satiety=99.5000");
    let error = decode(&text).expect_err("tampered save must fail");
    assert!(error.contains("checksum mismatch"), "{error}");
}

#[test]
fn newer_versions_are_rejected_without_touching_the_file() {
    let (_dir, store) = temp_store();
    let text = encode(&Game::new("Mochi", 1, 1), 5).replacen("TERMAGOTCHI 2", "TERMAGOTCHI 3", 1);
    fs::write(store.path(), &text).expect("write future save");

    match store.load() {
        LoadOutcome::Corrupt { message, .. } => {
            assert!(message.contains("unsupported save version"), "{message}");
            assert_eq!(fs::read_to_string(store.path()).unwrap(), text);
        }
        other => panic!("expected corruption, got {other:?}"),
    }
}

#[test]
fn unknown_fields_are_ignored() {
    let game = Game::new("Mochi", 1, 1);
    let text = encode(&game, 9);
    let (_, body) = text.split_once('\n').expect("header");
    let extended = format!("{body}future_field=42\n");
    let saved = decode(&reseal(extended)).expect("future field is ignored");
    assert_eq!(saved.game, game);
    assert_eq!(saved.saved_at, 9);
}

#[test]
fn missing_or_invalid_fields_are_rejected() {
    let game = Game::new("Mochi", 1, 1);
    let text = encode(&game, 9);
    let (_, body) = text.split_once('\n').expect("header");
    let without_bond: String = body
        .lines()
        .filter(|line| !line.starts_with("bond="))
        .map(|line| format!("{line}\n"))
        .collect();
    let error = decode(&reseal(without_bond)).expect_err("missing bond must fail");
    assert!(error.contains("missing field: bond"), "{error}");

    let bad_name = body.replace(
        &format!("name={}", hex_encode("Mochi")),
        &format!("name={}", hex_encode("Mo\nchi")),
    );
    let error = decode(&reseal(bad_name)).expect_err("bad name must fail");
    assert!(error.contains("invalid pet name"), "{error}");
}

#[test]
fn living_pet_with_a_death_cause_is_rejected() {
    let mut game = sample_game();
    game.alive = false;
    game.death = Some(DeathCause::Neglect);
    let text = encode(&game, 5).replace("alive=0", "alive=1");
    let (_, body) = text.split_once('\n').expect("header");
    let error = decode(&reseal(body.to_string())).expect_err("inconsistent save must fail");
    assert!(error.contains("living pet has a death cause"), "{error}");
}

#[test]
fn legacy_hatchwick_saves_load_and_drop_depot_data() {
    let (_dir, _store) = temp_store();
    let game = sample_game();
    let text = legacy_v1(&game, 777);
    let saved = decode(&text).expect("legacy save decodes");
    assert_eq!(saved.game, game);
    assert_eq!(saved.saved_at, 777);
}

#[test]
fn legacy_default_path_migrates_to_the_new_location() {
    let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = env::temp_dir().join(format!("termagotchi-migrate-{}-{id}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let legacy_path = dir.join("hatchwick").join("save.txt");
    fs::create_dir_all(legacy_path.parent().unwrap()).expect("legacy dir");
    let game = sample_game();
    fs::write(&legacy_path, legacy_v1(&game, 55)).expect("legacy save");
    let path = dir.join("termagotchi").join("save.txt");
    let store = Store {
        path: path.clone(),
        legacy_path: Some(legacy_path),
    };
    let saved = loaded(&store);
    assert_eq!(saved.game, game);
    assert!(path.exists(), "legacy save was migrated");
    assert!(
        fs::read_to_string(&path)
            .unwrap()
            .starts_with("TERMAGOTCHI 2 ")
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn missing_file_is_not_confused_with_corruption() {
    let (_dir, store) = temp_store();
    fs::write(
        store.with_suffix(".bak"),
        encode(&Game::new("Mochi", 1, 1), 1),
    )
    .expect("backup");
    assert!(matches!(store.load(), LoadOutcome::Missing));
}
