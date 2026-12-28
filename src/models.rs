use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Technique {
    Legato,
    AlternateEconomy,
    StringSkipping,
    TwoHandTapping,
    SweepPicking,
    BendingVibrato,
    PalmMuting,
}

impl Technique {
    pub const ALL: [Technique; 7] = [
        Technique::Legato,
        Technique::AlternateEconomy,
        Technique::StringSkipping,
        Technique::TwoHandTapping,
        Technique::SweepPicking,
        Technique::BendingVibrato,
        Technique::PalmMuting,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Technique::Legato => "Legato",
            Technique::AlternateEconomy => "Alternate & Economy Picking",
            Technique::StringSkipping => "String Skipping",
            Technique::TwoHandTapping => "Two-Hand Tapping",
            Technique::SweepPicking => "Sweep Picking",
            Technique::BendingVibrato => "Bending & Vibrato",
            Technique::PalmMuting => "Palm Muting & Rytme",
        }
    }

    pub fn short_label(&self) -> &'static str {
        match self {
            Technique::Legato => "Legato",
            Technique::AlternateEconomy => "Alt/Econ",
            Technique::StringSkipping => "Skip",
            Technique::TwoHandTapping => "Tap",
            Technique::SweepPicking => "Sweep",
            Technique::BendingVibrato => "Bend/Vib",
            Technique::PalmMuting => "P.M.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Difficulty {
    Beginner,
    Intermediate,
    Advanced,
    Shred,
}

impl Difficulty {
    pub fn label(&self) -> &'static str {
        match self {
            Difficulty::Beginner => "Begynder",
            Difficulty::Intermediate => "Øvet",
            Difficulty::Advanced => "Avanceret",
            Difficulty::Shred => "Shred",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NoteFeedback {
    Pending,
    Green,
    Yellow,
    Red,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabStep {
    pub string_idx: usize,
    pub fret: String,
    pub symbol: String,
    pub expected_hz: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Exercise {
    pub id: String,
    pub title: String,
    pub technique: Technique,
    pub difficulty: Difficulty,
    pub default_bpm: u32,
    pub target_bpm: u32,
    pub description: String,
    pub steps: Vec<TabStep>,
    pub is_custom: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tuning {
    Standard,
    DropD,
    HalfStepDown,
    Chromatic,
}

impl Tuning {
    pub const ALL: [Tuning; 4] = [
        Tuning::Standard,
        Tuning::DropD,
        Tuning::HalfStepDown,
        Tuning::Chromatic,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Tuning::Standard => "Standard E",
            Tuning::DropD => "Drop D",
            Tuning::HalfStepDown => "Half-Step Eb",
            Tuning::Chromatic => "Kromatisk",
        }
    }

    pub fn strings(&self) -> Vec<(&'static str, f32)> {
        match self {
            Tuning::Standard => vec![
                ("E", 82.41),
                ("A", 110.00),
                ("D", 146.83),
                ("G", 196.00),
                ("B", 246.94),
                ("e", 329.63),
            ],
            Tuning::DropD => vec![
                ("D", 73.42),
                ("A", 110.00),
                ("D", 146.83),
                ("G", 196.00),
                ("B", 246.94),
                ("e", 329.63),
            ],
            Tuning::HalfStepDown => vec![
                ("Eb", 77.78),
                ("Ab", 103.83),
                ("Db", 138.59),
                ("Gb", 185.00),
                ("Bb", 233.08),
                ("eb", 311.13),
            ],
            Tuning::Chromatic => vec![
                ("E", 82.41),
                ("A", 110.00),
                ("D", 146.83),
                ("G", 196.00),
                ("B", 246.94),
                ("e", 329.63),
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    pub exercise_id: String,
    pub exercise_title: String,
    pub technique: Technique,
    pub bpm: u32,
    pub accuracy_pct: f32,
    pub green_count: usize,
    pub yellow_count: usize,
    pub red_count: usize,
    pub timestamp: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppStorage {
    pub sessions: Vec<SessionRecord>,
    pub custom_exercises: Vec<Exercise>,
    pub bpm_records: std::collections::HashMap<String, u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Tuner,
    Exercises,
    Practice,
    CustomBuilder,
    DailyDrill,
    Stats,
}

impl ActiveTab {
    pub const NAV: [(ActiveTab, &'static str); 5] = [
        (ActiveTab::Tuner, "Tuner"),
        (ActiveTab::Exercises, "Drills"),
        (ActiveTab::Practice, "TAB"),
        (ActiveTab::Stats, "Stats"),
        (ActiveTab::CustomBuilder, "Lick"),
    ];
}
