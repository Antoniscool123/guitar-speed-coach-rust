/// Realtids YIN Pitch Detection algoritme.
pub struct YinDetector {
    pub sample_rate: f32,
    pub threshold: f32,
}

impl YinDetector {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            threshold: 0.15,
        }
    }

    pub fn detect_pitch(&self, samples: &[f32]) -> Option<f32> {
        if samples.len() < 512 {
            return None;
        }
        let rms = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt();
        if rms < 0.01 {
            return None;
        }

        let half_len = samples.len() / 2;
        let min_tau = (self.sample_rate / 1200.0) as usize;
        let max_tau = (self.sample_rate / 60.0).min(half_len as f32) as usize;
        if max_tau <= min_tau {
            return None;
        }

        let mut diff = vec![0.0f32; max_tau + 1];
        for tau in 1..=max_tau {
            let mut sum = 0.0f32;
            for i in 0..half_len {
                let delta = samples[i] - samples[i + tau];
                sum += delta * delta;
            }
            diff[tau] = sum;
        }

        let mut cmndf = vec![1.0f32; max_tau + 1];
        let mut running_sum = 0.0f32;
        for tau in 1..=max_tau {
            running_sum += diff[tau];
            cmndf[tau] = if running_sum > 0.0 {
                diff[tau] * (tau as f32) / running_sum
            } else {
                1.0
            };
        }

        let mut tau_estimate = None;
        for tau in min_tau..max_tau {
            if cmndf[tau] < self.threshold {
                let mut t = tau;
                while t + 1 < max_tau && cmndf[t + 1] < cmndf[t] {
                    t += 1;
                }
                tau_estimate = Some(t);
                break;
            }
        }

        let tau = tau_estimate?;
        let better_tau = if tau > 0 && tau < max_tau {
            let s0 = cmndf[tau - 1];
            let s1 = cmndf[tau];
            let s2 = cmndf[tau + 1];
            let denom = 2.0 * (2.0 * s1 - s2 - s0);
            if denom.abs() > 1e-6 {
                tau as f32 + (s2 - s0) / denom
            } else {
                tau as f32
            }
        } else {
            tau as f32
        };

        let freq = self.sample_rate / better_tau;
        if (60.0..=1200.0).contains(&freq) {
            Some(freq)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone)]
pub struct PitchInfo {
    pub freq_hz: f32,
    pub note_name: String,
    pub octave: i32,
    pub cents: f32,
    pub in_tune: bool,
}

const NOTE_NAMES: [&str; 12] = [
    "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
];

pub fn freq_to_note(freq_hz: f32) -> PitchInfo {
    let midi_float = 69.0 + 12.0 * (freq_hz / 440.0).log2();
    let midi_nearest = midi_float.round() as i32;
    let cents = (midi_float - midi_nearest as f32) * 100.0;
    let note_idx = ((midi_nearest % 12) + 12) % 12;
    let octave = (midi_nearest / 12) - 1;
    let in_tune = cents.abs() <= 3.0;

    PitchInfo {
        freq_hz,
        note_name: NOTE_NAMES[note_idx as usize].to_string(),
        octave,
        cents: cents.clamp(-50.0, 50.0),
        in_tune,
    }
}

pub fn string_fret_to_hz(string_idx: usize, fret: u32) -> f32 {
    let open_hz = match string_idx {
        0 => 329.63,
        1 => 246.94,
        2 => 196.00,
        3 => 146.83,
        4 => 110.00,
        _ => 82.41,
    };
    open_hz * 2.0f32.powf(fret as f32 / 12.0)
}
