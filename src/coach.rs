use crate::models::{NoteFeedback, SessionRecord, Technique};

pub fn evaluate_note(expected_hz: f32, detected_hz: Option<f32>) -> NoteFeedback {
    let Some(hz) = detected_hz else {
        return NoteFeedback::Red;
    };
    if expected_hz <= 0.0 {
        return NoteFeedback::Green;
    }
    let cents = 1200.0 * (hz / expected_hz).log2();
    if cents.abs() <= 15.0 {
        NoteFeedback::Green
    } else if cents.abs() <= 35.0 {
        NoteFeedback::Yellow
    } else {
        NoteFeedback::Red
    }
}

pub fn generate_feedback(
    technique: Technique,
    accuracy_pct: f32,
    yellow_count: usize,
    red_count: usize,
) -> String {
    let mut tips = Vec::new();
    if accuracy_pct >= 95.0 {
        tips.push("Fremragende kontrol og ren timing!");
    } else if accuracy_pct >= 80.0 {
        tips.push("Godt niveau – fokusér på de få gule/røde toner for 95%+.");
    } else {
        tips.push("Sænk tempoet 5–10 BPM og byg muskelhukommelse rent op.");
    }
    if yellow_count > red_count && yellow_count > 0 {
        tips.push("Let skæv intonation eller svage pull-offs/bends.");
    } else if red_count > 0 {
        tips.push("Hold øje med synkroniseringen mellem hænderne.");
    }
    let tech_tip = match technique {
        Technique::Legato => "Brug et skarpt flick på pull-offs.",
        Technique::AlternateEconomy => "Hold plekteret let vinklet (pickslanting).",
        Technique::StringSkipping => "Dæmp ubrugte strenge med håndroden.",
        Technique::TwoHandTapping => "Træk tap-fingeren let nedad for klar artikulation.",
        Technique::SweepPicking => "Rul fingrene én streng ad gangen.",
        Technique::BendingVibrato => "Støt med 2–3 fingre og lyt til måltonen.",
        Technique::PalmMuting => "Justér håndroden tæt ved stolen for stram definition.",
    };
    tips.push(tech_tip);
    tips.join(" ")
}

pub fn suggest_bpm_bump(sessions: &[SessionRecord], exercise_id: &str, current_bpm: u32) -> Option<u32> {
    let recent: Vec<&SessionRecord> = sessions
        .iter()
        .rev()
        .filter(|s| s.exercise_id == exercise_id)
        .take(3)
        .collect();
    if recent.len() == 3 && recent.iter().all(|s| s.accuracy_pct > 95.0) {
        Some((current_bpm + 3).min(240))
    } else {
        None
    }
}
