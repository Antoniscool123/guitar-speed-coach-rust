use std::time::{Duration, Instant};

pub struct Metronome {
    pub bpm: u32,
    pub beats_per_bar: u32,
    pub is_running: bool,
    pub speed_burst_enabled: bool,
    pub burst_bpm_delta: u32,
    pub current_beat: u32,
    pub current_bar: u32,
    pub beat_pulse: f32,
    last_tick: Option<Instant>,
    tap_times: Vec<Instant>,
}

impl Default for Metronome {
    fn default() -> Self {
        Self::new(90)
    }
}

impl Metronome {
    pub fn new(bpm: u32) -> Self {
        Self {
            bpm: bpm.clamp(40, 240),
            beats_per_bar: 4,
            is_running: false,
            speed_burst_enabled: false,
            burst_bpm_delta: 20,
            current_beat: 0,
            current_bar: 0,
            beat_pulse: 0.0,
            last_tick: None,
            tap_times: Vec::new(),
        }
    }

    pub fn start(&mut self) {
        self.is_running = true;
        self.current_beat = 0;
        self.current_bar = 0;
        self.beat_pulse = 1.0;
        self.last_tick = Some(Instant::now());
    }

    pub fn stop(&mut self) {
        self.is_running = false;
        self.beat_pulse = 0.0;
        self.last_tick = None;
    }

    pub fn is_burst_bar(&self) -> bool {
        self.speed_burst_enabled && (self.current_bar % 4 == 3)
    }

    pub fn effective_bpm(&self) -> u32 {
        let base = self.bpm.clamp(40, 240);
        if self.is_burst_bar() {
            (base + self.burst_bpm_delta).min(240)
        } else {
            base
        }
    }

    pub fn tap_tempo(&mut self) {
        let now = Instant::now();
        if let Some(last) = self.tap_times.last() {
            if now.duration_since(*last) > Duration::from_secs(2) {
                self.tap_times.clear();
            }
        }
        self.tap_times.push(now);
        if self.tap_times.len() > 5 {
            self.tap_times.remove(0);
        }
        if self.tap_times.len() >= 2 {
            let mut sum = 0.0f32;
            for w in self.tap_times.windows(2) {
                sum += w[1].duration_since(w[0]).as_secs_f32();
            }
            let avg = sum / (self.tap_times.len() - 1) as f32;
            if avg > 0.0 {
                self.bpm = (60.0 / avg).round().clamp(40.0, 240.0) as u32;
            }
        }
    }

    pub fn tick(&mut self, dt: f32) -> bool {
        self.beat_pulse = (self.beat_pulse - dt * 3.8).max(0.0);
        if !self.is_running {
            return false;
        }
        let now = Instant::now();
        let interval = Duration::from_secs_f32(60.0 / self.effective_bpm() as f32);
        match self.last_tick {
            None => {
                self.last_tick = Some(now);
                self.beat_pulse = 1.0;
                true
            }
            Some(prev) => {
                if now.duration_since(prev) >= interval {
                    self.last_tick = Some(now);
                    self.beat_pulse = 1.0;
                    self.current_beat = (self.current_beat + 1) % self.beats_per_bar;
                    if self.current_beat == 0 {
                        self.current_bar += 1;
                    }
                    true
                } else {
                    false
                }
            }
        }
    }
}
