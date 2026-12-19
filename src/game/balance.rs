//! Every tunable number lives here so the rules stay easy to read and adjust.

pub const MAX_STEP: f64 = 1.0;

// Life stages, measured in seconds of age.
pub const HATCH_AGE: f64 = 60.0;
pub const BABY_END: f64 = 10.0 * 60.0;
pub const CHILD_END: f64 = 60.0 * 60.0;
pub const TEEN_END: f64 = 4.0 * 60.0 * 60.0;
pub const ADULT_END: f64 = 24.0 * 60.0 * 60.0;
pub const LIFESPAN: f64 = 48.0 * 60.0 * 60.0;

// Time away: needs run at half speed for eight hours, then hold still.
// Age always keeps moving.
pub const OFFLINE_RATE: f64 = 0.5;
pub const OFFLINE_LIMIT: f64 = 8.0 * 60.0 * 60.0;
pub const OFFLINE_HEALTH_FLOOR: f64 = 15.0;

// Awake decay per second, before the stage multiplier.
pub const SATIETY_DECAY: f64 = 0.045;
pub const HAPPINESS_DECAY: f64 = 0.033;
pub const HYGIENE_DECAY: f64 = 0.028;
pub const ENERGY_DECAY: f64 = 0.022;
pub const ENERGY_RECOVERY: f64 = 0.09;

// Sleeping slows social and bodily needs.
pub const SLEEP_SATIETY_FACTOR: f64 = 0.5;
pub const SLEEP_HAPPINESS_FACTOR: f64 = 0.4;
pub const SLEEP_HYGIENE_FACTOR: f64 = 0.5;

// Illness and health.
pub const SICK_AT: f64 = 30.0;
pub const WELL_AT: f64 = 10.0;
pub const MEDICINE_WELL_AT: f64 = 15.0;
pub const ILLNESS_RISE: f64 = 0.35;
pub const ILLNESS_FALL: f64 = 0.08;
pub const SICK_HEALTH_DRAIN: f64 = 0.06;
pub const STARVING_HEALTH_DRAIN: f64 = 0.03;
pub const DIRTY_HEALTH_DRAIN: f64 = 0.02;
pub const HEALTH_RECOVERY: f64 = 0.015;

// Care mistakes.
pub const CARE_MISTAKE_SECS: f64 = 45.0;

// Actions.
pub const MEAL_SATIETY: f64 = 28.0;
pub const MEAL_WEIGHT: f64 = 0.25;
pub const TREAT_SATIETY: f64 = 8.0;
pub const TREAT_HAPPINESS: f64 = 14.0;
pub const TREAT_WEIGHT: f64 = 0.4;
pub const TREAT_HEALTH_COST: f64 = 2.0;
pub const TREAT_COOLDOWN: f64 = 30.0;
pub const CLEAN_HYGIENE: f64 = 45.0;
pub const MEDICINE_RELIEF: f64 = 45.0;
pub const MEDICINE_HEALTH: f64 = 2.0;
pub const MEDICINE_HAPPINESS_COST: f64 = 3.0;
pub const MEDICINE_COOLDOWN: f64 = 20.0;
pub const TRAIN_DISCIPLINE: f64 = 8.0;
pub const TRAIN_ENERGY_COST: f64 = 10.0;
pub const TRAIN_HAPPINESS_COST: f64 = 4.0;
pub const TRAIN_BOND: f64 = 1.5;
pub const TRAIN_WEIGHT: f64 = 0.1;
pub const TRAIN_COOLDOWN: f64 = 25.0;
pub const PET_BOND: f64 = 2.0;
pub const PET_HAPPINESS: f64 = 1.5;
pub const PET_COOLDOWN: f64 = 8.0;

// Mini-game payout.
pub const PLAY_ENERGY_COST: f64 = 12.0;
pub const PLAY_SATIETY_COST: f64 = 5.0;
pub const PLAY_HAPPINESS_BASE: f64 = 6.0;
pub const PLAY_HAPPINESS_PER_POINT: f64 = 0.8;
pub const PLAY_HAPPINESS_CAP: f64 = 32.0;
/// Extra happiness for each star earned in a finished round.
pub const PLAY_STAR_BONUS: f64 = 1.5;
pub const PLAY_BOND: f64 = 2.0;
pub const PLAY_DISCIPLINE: f64 = 0.5;
pub const PLAY_WEIGHT_BASE: f64 = 0.1;
pub const PLAY_WEIGHT_PER_POINT: f64 = 0.01;
pub const PLAY_ABORT_ENERGY_COST: f64 = 4.0;

// Adult forms.
pub const SPARK_DISCIPLINE: f64 = 55.0;
pub const CLEAN_PAST_MAX_MISTAKES: u32 = 2;

pub const WEIGHT_MIN: f64 = 3.0;
pub const WEIGHT_MAX: f64 = 30.0;
pub const HEALTHY_WEIGHT: f64 = 23.0;
