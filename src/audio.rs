use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc, Mutex};

pub struct AudioEngine {
    pub latest_samples: Arc<Mutex<Vec<f32>>>,
    pub sample_rate: f32,
    pub mic_active: bool,
    pub status_message: String,
    _input_stream: Option<cpal::Stream>,
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioEngine {
    pub fn new() -> Self {
        Self {
            latest_samples: Arc::new(Mutex::new(Vec::with_capacity(2048))),
            sample_rate: 44100.0,
            mic_active: false,
            status_message: "Mikrofon klar".to_string(),
            _input_stream: None,
        }
    }

    pub fn start_mic(&mut self) {
        if self.mic_active {
            return;
        }
        let host = cpal::default_host();
        let Some(device) = host.default_input_device() else {
            self.status_message = "Ingen mikrofon fundet".to_string();
            return;
        };
        let Ok(config) = device.default_input_config() else {
            self.status_message = "Fejl ved mikrofon-konfiguration".to_string();
            return;
        };
        self.sample_rate = config.sample_rate().0 as f32;
        let samples_arc = Arc::clone(&self.latest_samples);

        let stream_res = device.build_input_stream(
            &config.into(),
            move |data: &[f32], _| {
                if let Ok(mut buf) = samples_arc.lock() {
                    buf.extend_from_slice(data);
                    if buf.len() > 2048 {
                        let overflow = buf.len() - 2048;
                        buf.drain(0..overflow);
                    }
                }
            },
            move |err| eprintln!("Audio error: {}", err),
            None,
        );

        match stream_res {
            Ok(stream) => {
                if stream.play().is_ok() {
                    self._input_stream = Some(stream);
                    self.mic_active = true;
                    self.status_message = format!("Lytter • {} Hz", self.sample_rate as u32);
                } else {
                    self.status_message = "Kunne ikke starte audio stream".to_string();
                }
            }
            Err(e) => self.status_message = format!("Mikrofonfejl: {}", e),
        }
    }

    pub fn stop_mic(&mut self) {
        self._input_stream = None;
        self.mic_active = false;
        self.status_message = "Mikrofon stoppet".to_string();
    }

    pub fn get_samples(&self) -> Vec<f32> {
        self.latest_samples.lock().map(|b| b.clone()).unwrap_or_default()
    }
}

pub fn play_reference_tone(freq_hz: f32, duration_secs: f32) {
    std::thread::spawn(move || {
        let host = cpal::default_host();
        let Some(device) = host.default_output_device() else { return };
        let Ok(config) = device.default_output_config() else { return };
        let sample_rate = config.sample_rate().0 as f32;
        let channels = config.channels() as usize;
        let mut sample_clock = 0.0f32;
        let total_samples = (duration_secs * sample_rate) as usize;
        let mut emitted = 0usize;

        let stream = device.build_output_stream(
            &config.into(),
            move |data: &mut [f32], _| {
                for frame in data.chunks_mut(channels) {
                    let progress = emitted as f32 / total_samples.max(1) as f32;
                    let env = if progress < 0.05 {
                        progress / 0.05
                    } else if progress > 0.7 {
                        ((1.0 - progress) / 0.3).max(0.0)
                    } else {
                        1.0
                    };
                    let val = if emitted < total_samples {
                        (sample_clock * freq_hz * 2.0 * std::f32::consts::PI / sample_rate).sin() * 0.25 * env
                    } else {
                        0.0
                    };
                    sample_clock += 1.0;
                    emitted += 1;
                    for s in frame.iter_mut() {
                        *s = val;
                    }
                }
            },
            |_err| {},
            None,
        );

        if let Ok(stream) = stream {
            let _ = stream.play();
            std::thread::sleep(std::time::Duration::from_secs_f32(duration_secs + 0.05));
        }
    });
}
