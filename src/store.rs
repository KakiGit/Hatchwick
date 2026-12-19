use std::collections::HashMap;
use std::env;
use std::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use crate::game::{
    CD_MEDICINE, CD_PET, CD_TRAIN, CD_TREAT, COOLDOWN_SLOTS, DeathCause, Game, Species, Stage,
};
use crate::rng::Rng;

const MAGIC: &str = "TERMAGOTCHI";
const VERSION: &str = "2";
const LEGACY_MAGIC: &str = "HATCHWICK";
const LEGACY_VERSION: &str = "1";

#[derive(Debug)]
pub struct Saved {
    pub game: Game,
    pub saved_at: u64,
}

#[derive(Debug)]
pub enum LoadOutcome {
    Missing,
    Loaded(Saved),
    Corrupt {
        message: String,
        backup: Option<Saved>,
    },
}

enum ReadError {
    Missing,
    Invalid(String),
}

#[derive(Debug, Clone)]
pub struct Store {
    path: PathBuf,
    legacy_path: Option<PathBuf>,
}

impl Store {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            legacy_path: None,
        }
    }

    pub fn from_env() -> Self {
        if let Some(path) = env::var_os("TERMAGOTCHI_SAVE").filter(|v| !v.is_empty()) {
            return Self::new(path);
        }
        if let Some(path) = env::var_os("HATCHWICK_SAVE").filter(|v| !v.is_empty()) {
            return Self::new(path);
        }
        let data_home = data_home();
        let path = data_home.join("termagotchi").join("save.txt");
        let legacy = data_home.join("hatchwick").join("save.txt");
        Self {
            path,
            legacy_path: legacy.exists().then_some(legacy),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> LoadOutcome {
        match read_saved(&self.path) {
            Ok(saved) => LoadOutcome::Loaded(saved),
            Err(ReadError::Missing) => self.load_legacy(),
            Err(ReadError::Invalid(message)) => LoadOutcome::Corrupt {
                message,
                backup: read_saved(&with_suffix(&self.path, ".bak")).ok(),
            },
        }
    }

    fn load_legacy(&self) -> LoadOutcome {
        let Some(legacy) = &self.legacy_path else {
            return LoadOutcome::Missing;
        };
        match read_saved(legacy) {
            Ok(saved) => {
                // Migrate the legacy save into the Termagotchi location.
                let _ = self.save(&saved.game, saved.saved_at);
                LoadOutcome::Loaded(saved)
            }
            Err(ReadError::Missing) => LoadOutcome::Missing,
            Err(ReadError::Invalid(message)) => LoadOutcome::Corrupt {
                message,
                backup: read_saved(&with_suffix(legacy, ".bak")).ok(),
            },
        }
    }

    pub fn save(&self, game: &Game, saved_at: u64) -> io::Result<()> {
        if let Some(parent) = self.path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }

        let temp = with_suffix(&self.path, ".tmp");
        let backup = with_suffix(&self.path, ".bak");
        write_synced(&temp, encode(game, saved_at).as_bytes())?;
        self.rotate_backup(&backup)?;
        replace_file(&temp, &self.path)
    }

    #[cfg(test)]
    fn with_suffix(&self, suffix: &str) -> PathBuf {
        with_suffix(&self.path, suffix)
    }

    fn rotate_backup(&self, backup: &Path) -> io::Result<()> {
        let Ok(existing) = fs::read_to_string(&self.path) else {
            return Ok(());
        };
        if decode(&existing).is_err() {
            return Ok(());
        }
        fs::copy(&self.path, backup)?;
        Ok(())
    }
}

fn data_home() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("HOME")
                .filter(|v| !v.is_empty())
                .map(|home| PathBuf::from(home).join(".local").join("share"))
        })
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn default_path() -> PathBuf {
    Store::from_env().path
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

fn read_saved(path: &Path) -> Result<Saved, ReadError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Err(ReadError::Missing),
        Err(error) => return Err(ReadError::Invalid(format!("cannot read file: {error}"))),
    };
    decode(&text).map_err(ReadError::Invalid)
}

fn write_synced(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(not(windows))]
fn replace_file(temp: &Path, destination: &Path) -> io::Result<()> {
    fs::rename(temp, destination)
}

#[cfg(windows)]
fn replace_file(temp: &Path, destination: &Path) -> io::Result<()> {
    if destination.exists() {
        fs::remove_file(destination)?;
    }
    fs::rename(temp, destination)
}

fn encode(game: &Game, saved_at: u64) -> String {
    let mut body = String::new();
    add(&mut body, "saved_at", saved_at);
    add(&mut body, "name", hex_encode(&game.name));
    add(&mut body, "stage", game.stage.token());
    add(&mut body, "species", game.species.token());
    add(&mut body, "age", float(game.age));
    add(&mut body, "generation", game.generation);
    add(&mut body, "satiety", float(game.satiety));
    add(&mut body, "happiness", float(game.happiness));
    add(&mut body, "energy", float(game.energy));
    add(&mut body, "hygiene", float(game.hygiene));
    add(&mut body, "health", float(game.health));
    add(&mut body, "bond", float(game.bond));
    add(&mut body, "discipline", float(game.discipline));
    add(&mut body, "weight", float(game.weight));
    add(&mut body, "illness", float(game.illness));
    add(&mut body, "sick", u8::from(game.sick));
    add(&mut body, "care_mistakes", game.care_mistakes);
    add(&mut body, "neglect_secs", float(game.neglect_secs));
    add(&mut body, "asleep", u8::from(game.asleep));
    add(&mut body, "alive", u8::from(game.alive));
    add(
        &mut body,
        "death",
        game.death.map_or("none", DeathCause::token),
    );
    add(&mut body, "cd_treat", float(game.cooldowns[CD_TREAT]));
    add(&mut body, "cd_medicine", float(game.cooldowns[CD_MEDICINE]));
    add(&mut body, "cd_train", float(game.cooldowns[CD_TRAIN]));
    add(&mut body, "cd_pet", float(game.cooldowns[CD_PET]));
    add(&mut body, "rng_state", game.rng.state);
    add(&mut body, "hatch_seed", game.hatch_seed);

    let sum = checksum(body.as_bytes());
    format!("{MAGIC} {VERSION} {sum:016x}\n{body}")
}

fn decode(text: &str) -> Result<Saved, String> {
    let (header, body) = text
        .split_once('\n')
        .ok_or_else(|| "missing header".to_string())?;
    verify_header(header, body)?;
    let fields = parse_fields(body)?;
    build_saved(&fields)
}

fn verify_header(header: &str, body: &str) -> Result<(), String> {
    let mut parts = header.split_whitespace();
    let magic = parts
        .next()
        .ok_or_else(|| "not a Termagotchi save".to_string())?;
    let version = parts
        .next()
        .ok_or_else(|| "not a Termagotchi save".to_string())?;
    let known_magic = matches!(
        (magic, version),
        (MAGIC, VERSION) | (MAGIC, LEGACY_VERSION) | (LEGACY_MAGIC, LEGACY_VERSION)
    );
    if !known_magic {
        if matches!(magic, MAGIC | LEGACY_MAGIC) {
            return Err(format!("unsupported save version: {version}"));
        }
        return Err("not a Termagotchi save".to_string());
    }
    let sum_text = parts.next().ok_or_else(|| "missing checksum".to_string())?;
    if parts.next().is_some() {
        return Err("malformed header".to_string());
    }
    let expected = u64::from_str_radix(sum_text, 16).map_err(|_| "invalid checksum".to_string())?;
    if checksum(body.as_bytes()) != expected {
        return Err("checksum mismatch".to_string());
    }
    Ok(())
}

fn parse_fields(body: &str) -> Result<HashMap<&str, &str>, String> {
    let mut fields = HashMap::new();
    for line in body.lines().filter(|line| !line.is_empty()) {
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| "malformed field".to_string())?;
        if key.is_empty() {
            return Err("empty field name".to_string());
        }
        if fields.insert(key, value).is_some() {
            return Err(format!("duplicate field: {key}"));
        }
    }
    Ok(fields)
}

fn build_saved(fields: &HashMap<&str, &str>) -> Result<Saved, String> {
    macro_rules! get {
        ($key:literal) => {
            fields
                .get($key)
                .copied()
                .ok_or_else(|| format!("missing field: {}", $key))?
        };
    }

    let name = decode_hex(get!("name"))?;
    if !valid_name(&name) {
        return Err("invalid pet name".to_string());
    }
    let stage = Stage::from_token(get!("stage")).ok_or_else(|| "invalid stage".to_string())?;
    let species =
        Species::from_token(get!("species")).ok_or_else(|| "invalid species".to_string())?;
    let alive = parse_bool(get!("alive"), "alive")?;
    let death = parse_death(get!("death"))?;
    match (alive, death) {
        (true, Some(_)) => return Err("living pet has a death cause".to_string()),
        (false, None) => return Err("dead pet has no death cause".to_string()),
        _ => {}
    }

    let mut cooldowns = [0.0; COOLDOWN_SLOTS];
    cooldowns[CD_TREAT] = parse_f64(get!("cd_treat"), "cd_treat")?;
    cooldowns[CD_MEDICINE] = parse_f64(get!("cd_medicine"), "cd_medicine")?;
    cooldowns[CD_TRAIN] = parse_f64(get!("cd_train"), "cd_train")?;
    cooldowns[CD_PET] = parse_f64(get!("cd_pet"), "cd_pet")?;

    let rng_state = parse_u64(get!("rng_state"), "rng_state")?;
    let hatch_seed = parse_u64(get!("hatch_seed"), "hatch_seed")?;

    let mut game = Game {
        name,
        stage,
        species,
        age: parse_f64(get!("age"), "age")?,
        generation: parse_u32(get!("generation"), "generation")?,
        satiety: parse_f64(get!("satiety"), "satiety")?,
        happiness: parse_f64(get!("happiness"), "happiness")?,
        energy: parse_f64(get!("energy"), "energy")?,
        hygiene: parse_f64(get!("hygiene"), "hygiene")?,
        health: parse_f64(get!("health"), "health")?,
        bond: parse_f64(get!("bond"), "bond")?,
        discipline: parse_f64(get!("discipline"), "discipline")?,
        weight: parse_f64(get!("weight"), "weight")?,
        illness: parse_f64(get!("illness"), "illness")?,
        sick: parse_bool(get!("sick"), "sick")?,
        care_mistakes: parse_u32(get!("care_mistakes"), "care_mistakes")?,
        neglect_secs: parse_f64(get!("neglect_secs"), "neglect_secs")?,
        asleep: parse_bool(get!("asleep"), "asleep")?,
        alive,
        death,
        cooldowns,
        rng: Rng::from_state(rng_state),
        hatch_seed,
        palette: 0,
    };
    game.sanitize();
    Ok(Saved {
        game,
        saved_at: parse_u64(get!("saved_at"), "saved_at")?,
    })
}

fn parse_bool(text: &str, key: &str) -> Result<bool, String> {
    match text {
        "0" => Ok(false),
        "1" => Ok(true),
        _ => Err(format!("invalid boolean: {key}")),
    }
}

fn parse_death(text: &str) -> Result<Option<DeathCause>, String> {
    if text == "none" {
        return Ok(None);
    }
    DeathCause::from_token(text)
        .map(Some)
        .ok_or_else(|| "invalid death cause".to_string())
}

fn parse_f64(text: &str, key: &str) -> Result<f64, String> {
    let value: f64 = text.parse().map_err(|_| format!("invalid number: {key}"))?;
    if value.is_finite() {
        Ok(value)
    } else {
        Err(format!("non-finite number: {key}"))
    }
}

fn parse_u32(text: &str, key: &str) -> Result<u32, String> {
    text.parse().map_err(|_| format!("invalid integer: {key}"))
}

fn parse_u64(text: &str, key: &str) -> Result<u64, String> {
    text.parse().map_err(|_| format!("invalid integer: {key}"))
}

fn add(body: &mut String, key: &str, value: impl std::fmt::Display) {
    let _ = writeln!(body, "{key}={value}");
}

fn float(value: f64) -> String {
    format!("{value:.4}")
}

fn valid_name(name: &str) -> bool {
    let count = name.chars().count();
    (1..=12).contains(&count)
        && !name.trim().is_empty()
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == ' ' || ch == '-' || ch == '_')
}

fn hex_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    for byte in text.as_bytes() {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn decode_hex(text: &str) -> Result<String, String> {
    if !text.len().is_multiple_of(2) {
        return Err("invalid name encoding".to_string());
    }
    let mut bytes = Vec::with_capacity(text.len() / 2);
    for pair in text.as_bytes().as_chunks::<2>().0 {
        let pair = std::str::from_utf8(pair).map_err(|_| "invalid name encoding".to_string())?;
        let byte = u8::from_str_radix(pair, 16).map_err(|_| "invalid name encoding".to_string())?;
        bytes.push(byte);
    }
    String::from_utf8(bytes).map_err(|_| "name is not valid text".to_string())
}

fn checksum(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests;
