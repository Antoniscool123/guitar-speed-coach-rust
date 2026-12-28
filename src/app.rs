use crate::audio::{play_reference_tone, AudioEngine};
use crate::coach::{evaluate_note, generate_feedback, suggest_bpm_bump};
use crate::data::default_exercises;
use crate::metronome::Metronome;
use crate::models::{
    ActiveTab, AppStorage, Difficulty, Exercise, NoteFeedback, SessionRecord, TabStep, Technique,
    Tuning,
};
use crate::storage::{load_storage, save_storage};
use crate::theme::{
    animated_play_button, animated_toggle, apply_glass_theme, glass_card, paint_ambient_background,
    pill_badge, GlassPalette,
};
use crate::tuner::{freq_to_note, string_fret_to_hz, PitchInfo, YinDetector};
use chrono::Local;
use egui::{Color32, FontId, Frame, Margin, Pos2, Rect, RichText, Rounding, Sense, Stroke, Vec2};
use std::time::{Duration, Instant};

pub struct GuitarCoachApp {
    pub active_tab: ActiveTab,
    pub tuning: Tuning,
    pub audio: AudioEngine,
    pub detector: YinDetector,
    pub current_pitch: Option<PitchInfo>,
    pub animated_cents: f32,
    pub nav_pill_x: f32,
    pub simulated_hz: f32,
    pub use_simulation: bool,

    pub exercises: Vec<Exercise>,
    pub selected_technique: Option<Technique>,
    pub selected_exercise_idx: usize,
    pub step_feedback: Vec<NoteFeedback>,
    pub current_step_idx: usize,

    pub metronome: Metronome,
    pub storage: AppStorage,
    pub last_coach_feedback: String,
    pub suggested_bpm: Option<u32>,

    pub custom_title: String,
    pub custom_technique: Technique,
    pub custom_bpm: u32,
    pub custom_string_idx: usize,
    pub custom_fret: String,
    pub custom_symbol: String,
    pub custom_steps: Vec<TabStep>,

    pub drill_running: bool,
    pub drill_start: Option<Instant>,
    pub drill_duration: Duration,
    last_frame: Instant,
}

impl GuitarCoachApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_glass_theme(&cc.egui_ctx);
        let storage = load_storage();
        let mut exercises = default_exercises();
        exercises.extend(storage.custom_exercises.clone());
        let first_len = exercises.first().map(|e| e.steps.len()).unwrap_or(0);
        let first_bpm = exercises.first().map(|e| e.default_bpm).unwrap_or(90);

        Self {
            active_tab: ActiveTab::Tuner,
            tuning: Tuning::Standard,
            audio: AudioEngine::new(),
            detector: YinDetector::new(44100.0),
            current_pitch: Some(freq_to_note(329.63)), // Start pænt på E4
            animated_cents: 0.0,
            nav_pill_x: 0.0,
            simulated_hz: 329.63,
            use_simulation: true,

            exercises,
            selected_technique: None,
            selected_exercise_idx: 0,
            step_feedback: vec![NoteFeedback::Pending; first_len],
            current_step_idx: 0,

            metronome: Metronome::new(first_bpm),
            storage,
            last_coach_feedback: "96% Accuracy • Ready for +3 BPM".into(),
            suggested_bpm: None,

            custom_title: "Mit Custom Lick".into(),
            custom_technique: Technique::Legato,
            custom_bpm: 100,
            custom_string_idx: 0,
            custom_fret: "12".into(),
            custom_symbol: "H".into(),
            custom_steps: Vec::new(),

            drill_running: false,
            drill_start: None,
            drill_duration: Duration::from_secs(300),
            last_frame: Instant::now(),
        }
    }

    pub fn select_exercise(&mut self, idx: usize) {
        if idx < self.exercises.len() {
            self.selected_exercise_idx = idx;
            let ex = &self.exercises[idx];
            self.step_feedback = vec![NoteFeedback::Pending; ex.steps.len()];
            self.current_step_idx = 0;
            self.metronome.bpm = ex.default_bpm;
            self.suggested_bpm = suggest_bpm_bump(&self.storage.sessions, &ex.id, self.metronome.bpm);
            self.active_tab = ActiveTab::Practice;
        }
    }

    pub fn record_session(&mut self) {
        let ex = self.exercises[self.selected_exercise_idx].clone();
        let green = self.step_feedback.iter().filter(|f| **f == NoteFeedback::Green).count();
        let yellow = self.step_feedback.iter().filter(|f| **f == NoteFeedback::Yellow).count();
        let red = self.step_feedback.iter().filter(|f| **f == NoteFeedback::Red).count();
        let total = (green + yellow + red).max(1) as f32;
        let accuracy_pct = (green as f32 / total) * 100.0;

        self.last_coach_feedback = generate_feedback(ex.technique, accuracy_pct, yellow, red);

        let record = SessionRecord {
            exercise_id: ex.id.clone(),
            exercise_title: ex.title.clone(),
            technique: ex.technique,
            bpm: self.metronome.bpm,
            accuracy_pct,
            green_count: green,
            yellow_count: yellow,
            red_count: red,
            timestamp: Local::now().format("%Y-%m-%d %H:%M").to_string(),
        };

        if accuracy_pct >= 80.0 {
            let entry = self.storage.bpm_records.entry(ex.id.clone()).or_insert(0);
            if self.metronome.bpm > *entry {
                *entry = self.metronome.bpm;
            }
        }
        self.storage.sessions.push(record);
        self.suggested_bpm = suggest_bpm_bump(&self.storage.sessions, &ex.id, self.metronome.bpm);
        save_storage(&self.storage);
    }

    pub fn add_custom_step(&mut self) {
        let fret_num = self.custom_fret.trim().parse::<u32>().unwrap_or(0);
        self.custom_steps.push(TabStep {
            string_idx: self.custom_string_idx,
            fret: self.custom_fret.trim().to_string(),
            symbol: self.custom_symbol.clone(),
            expected_hz: string_fret_to_hz(self.custom_string_idx, fret_num),
        });
    }

    pub fn save_custom_exercise(&mut self) {
        if self.custom_steps.is_empty() {
            return;
        }
        let ex = Exercise {
            id: format!("custom_{}", Local::now().timestamp()),
            title: self.custom_title.clone(),
            technique: self.custom_technique,
            difficulty: Difficulty::Intermediate,
            default_bpm: self.custom_bpm.clamp(40, 240),
            target_bpm: (self.custom_bpm + 40).min(240),
            description: "Brugerdefineret lick.".into(),
            steps: self.custom_steps.clone(),
            is_custom: true,
        };
        self.storage.custom_exercises.push(ex.clone());
        self.exercises.push(ex);
        self.custom_steps.clear();
        save_storage(&self.storage);
    }

    fn update_state(&mut self, dt: f32) {
        if self.use_simulation {
            self.current_pitch = Some(freq_to_note(self.simulated_hz));
        } else if self.audio.mic_active {
            let samples = self.audio.get_samples();
            self.detector.sample_rate = self.audio.sample_rate;
            if let Some(hz) = self.detector.detect_pitch(&samples) {
                self.current_pitch = Some(freq_to_note(hz));
            }
        }

        // Glidende spring-animation til tuner-nålen
        let target_cents = self.current_pitch.as_ref().map(|p| p.cents).unwrap_or(0.0);
        self.animated_cents += (target_cents - self.animated_cents) * (dt * 12.0).min(1.0);

        if self.metronome.tick(dt) && self.active_tab == ActiveTab::Practice {
            let ex = &self.exercises[self.selected_exercise_idx];
            if !ex.steps.is_empty() {
                let expected = ex.steps[self.current_step_idx].expected_hz;
                let detected = self.current_pitch.as_ref().map(|p| p.freq_hz);
                self.step_feedback[self.current_step_idx] = evaluate_note(expected, detected);

                self.current_step_idx += 1;
                if self.current_step_idx >= ex.steps.len() {
                    self.current_step_idx = 0;
                    self.record_session();
                }
            }
        }
    }
}

impl eframe::App for GuitarCoachApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32().min(0.1);
        self.last_frame = now;
        let time = ctx.input(|i| i.time);

        self.update_state(dt);
        // 60 FPS for silkeblød Liquid Glass animation
        ctx.request_repaint_after(Duration::from_millis(16));

        let screen_rect = ctx.screen_rect();
        paint_ambient_background(ctx, screen_rect, time);

        // Minimalistisk Header
        egui::TopBottomPanel::top("glass_header")
            .frame(Frame::none().inner_margin(Margin::symmetric(20.0, 14.0)))
            .show(ctx, |ui| {
                pill_badge(
                    ui,
                    "AI COACH",
                    GlassPalette::TEXT_SECONDARY,
                    GlassPalette::GLASS_FILL_SOFT,
                    GlassPalette::GLASS_BORDER,
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Guitar Speed Coach")
                        .font(FontId::proportional(24.0))
                        .strong()
                        .color(GlassPalette::TEXT_PRIMARY),
                );
            });

        // Flydende Pill Bund-Navigation (Floating Glass Tab Bar)
        egui::TopBottomPanel::bottom("floating_nav")
            .frame(Frame::none().inner_margin(Margin::symmetric(16.0, 12.0)))
            .show(ctx, |ui| {
                Frame::none()
                    .fill(Color32::from_rgba_premultiplied(24, 32, 42, 210))
                    .stroke(Stroke::new(1.0, GlassPalette::GLASS_BORDER_BRIGHT))
                    .rounding(Rounding::same(99.0))
                    .inner_margin(Margin::symmetric(6.0, 6.0))
                    .show(ui, |ui| {
                        let nav_items = ActiveTab::NAV;
                        let count = nav_items.len() as f32;
                        let avail_w = ui.available_width();
                        let item_w = avail_w / count;
                        let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 42.0), Sense::hover());

                        let active_idx = nav_items
                            .iter()
                            .position(|(t, _)| *t == self.active_tab)
                            .unwrap_or(0) as f32;
                        let target_x = bar_rect.left() + active_idx * item_w;
                        if self.nav_pill_x == 0.0 {
                            self.nav_pill_x = target_x;
                        }
                        self.nav_pill_x += (target_x - self.nav_pill_x) * (dt * 14.0).min(1.0);

                        // Glidende aktiv pill bag det valgte tab
                        let pill_rect = Rect::from_min_size(
                            Pos2::new(self.nav_pill_x, bar_rect.top()),
                            Vec2::new(item_w, 42.0),
                        );
                        ui.painter().rect_filled(
                            pill_rect,
                            Rounding::same(99.0),
                            Color32::from_rgba_premultiplied(255, 255, 255, 28),
                        );
                        ui.painter().rect_stroke(
                            pill_rect,
                            Rounding::same(99.0),
                            Stroke::new(0.8, GlassPalette::GLASS_BORDER),
                        );

                        for (i, (tab, label)) in nav_items.iter().enumerate() {
                            let r = Rect::from_min_size(
                                Pos2::new(bar_rect.left() + i as f32 * item_w, bar_rect.top()),
                                Vec2::new(item_w, 42.0),
                            );
                            let resp = ui.interact(r, ui.id().with(label), Sense::click());
                            if resp.clicked() {
                                self.active_tab = *tab;
                            }
                            let is_active = self.active_tab == *tab;
                            let color = if is_active {
                                GlassPalette::ACCENT_GREEN
                            } else {
                                GlassPalette::TEXT_SECONDARY
                            };
                            ui.painter().text(
                                r.center(),
                                egui::Align2::CENTER_CENTER,
                                *label,
                                FontId::proportional(13.0),
                                color,
                            );
                        }
                    });
            });

        egui::CentralPanel::default()
            .frame(Frame::none().inner_margin(Margin::symmetric(18.0, 4.0)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    match self.active_tab {
                        ActiveTab::Tuner => {
                            self.ui_tuner_card(ui, time);
                            ui.add_space(12.0);
                            self.ui_metronome_card(ui);
                        }
                        ActiveTab::Exercises => self.ui_exercises(ui),
                        ActiveTab::Practice => {
                            self.ui_tab_card(ui);
                            ui.add_space(12.0);
                            self.ui_metronome_card(ui);
                        }
                        ActiveTab::CustomBuilder => self.ui_custom_builder(ui),
                        ActiveTab::DailyDrill => self.ui_daily_drill(ui),
                        ActiveTab::Stats => self.ui_stats(ui),
                    }
                    ui.add_space(12.0);
                });
            });
    }
}

impl GuitarCoachApp {
    fn ui_tuner_card(&mut self, ui: &mut egui::Ui, time: f64) {
        glass_card(ui, |ui| {
            let pitch_opt = self.current_pitch.clone();
            let in_tune = pitch_opt.as_ref().map(|p| p.in_tune).unwrap_or(false);

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("Tuner").size(16.0).strong());
                    ui.label(RichText::new(self.tuning.label()).small().color(GlassPalette::TEXT_MUTED));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if in_tune {
                        let pulse = ((time * 4.0).sin() as f32 * 0.5 + 0.5) * 20.0;
                        let border = Color32::from_rgba_premultiplied(
                            66,
                            214,
                            142,
                            (180.0 + pulse) as u8,
                        );
                        pill_badge(
                            ui,
                            "IN TUNE",
                            GlassPalette::ACCENT_GREEN,
                            GlassPalette::ACCENT_GREEN_SOFT,
                            border,
                        );
                    } else if self.audio.mic_active {
                        if ui.button("Stop Mic").clicked() {
                            self.audio.stop_mic();
                        }
                    } else if ui.button("Start Mic").clicked() {
                        self.use_simulation = false;
                        self.audio.start_mic();
                    }
                });
            });

            ui.add_space(10.0);

            // Minimalistisk bue-tuner med glidende animeret nål
            let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 72.0), Sense::hover());
            let painter = ui.painter();
            let center_x = rect.center().x;
            let arc_cy = rect.bottom() + 92.0;
            let arc_r = 152.0;

            for c in (-50..=50).step_by(2) {
                let t = c as f32 / 50.0;
                let angle = -std::f32::consts::FRAC_PI_2 + t * 0.62;
                let is_major = c % 10 == 0;
                let inner_r = if is_major { arc_r - 12.0 } else { arc_r - 6.0 };
                let p1 = Pos2::new(center_x + angle.cos() * inner_r, arc_cy + angle.sin() * inner_r);
                let p2 = Pos2::new(center_x + angle.cos() * arc_r, arc_cy + angle.sin() * arc_r);
                let stroke = if c == 0 {
                    Stroke::new(2.0, GlassPalette::ACCENT_GREEN)
                } else if is_major {
                    Stroke::new(1.2, GlassPalette::TEXT_SECONDARY)
                } else {
                    Stroke::new(0.8, Color32::from_rgba_premultiplied(154, 166, 178, 80))
                };
                painter.line_segment([p1, p2], stroke);
            }

            // Glidende animeret nål
            let nt = (self.animated_cents / 50.0).clamp(-1.0, 1.0);
            let n_angle = -std::f32::consts::FRAC_PI_2 + nt * 0.62;
            let np1 = Pos2::new(center_x + n_angle.cos() * (arc_r - 22.0), arc_cy + n_angle.sin() * (arc_r - 22.0));
            let np2 = Pos2::new(center_x + n_angle.cos() * (arc_r + 2.0), arc_cy + n_angle.sin() * (arc_r + 2.0));
            let n_color = if self.animated_cents.abs() <= 3.0 {
                GlassPalette::ACCENT_GREEN
            } else if self.animated_cents.abs() <= 15.0 {
                GlassPalette::ACCENT_YELLOW
            } else {
                GlassPalette::ACCENT_RED
            };
            painter.line_segment([np1, np2], Stroke::new(3.0, n_color));

            ui.vertical_centered(|ui| {
                if let Some(p) = pitch_opt {
                    ui.label(
                        RichText::new(format!("{}{}", p.note_name, p.octave))
                            .font(FontId::proportional(44.0))
                            .strong()
                            .color(GlassPalette::TEXT_PRIMARY),
                    );
                    ui.label(
                        RichText::new(format!("{:+.0} cents • {:.1} Hz", self.animated_cents, p.freq_hz))
                            .small()
                            .color(GlassPalette::TEXT_SECONDARY),
                    );
                } else {
                    ui.label(RichText::new("Spil en streng...").color(GlassPalette::TEXT_MUTED));
                }
            });

            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                for (name, hz) in self.tuning.strings() {
                    if ui.button(format!(" {} ", name)).clicked() {
                        play_reference_tone(hz, 1.1);
                        if self.use_simulation {
                            self.simulated_hz = hz;
                        }
                    }
                }
            });
        });
    }

    fn ui_tab_card(&mut self, ui: &mut egui::Ui) {
        let ex = self.exercises[self.selected_exercise_idx].clone();
        glass_card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(&ex.title).size(16.0).strong());
                    ui.label(
                        RichText::new(format!("{} BPM Target • {}", ex.target_bpm, ex.difficulty.label()))
                            .small()
                            .color(GlassPalette::TEXT_MUTED),
                    );
                });
            });
            ui.add_space(10.0);

            let string_names = ["e", "B", "G", "D", "A", "E"];
            for s in 0..6 {
                ui.horizontal(|ui| {
                    ui.monospace(RichText::new(format!("{} ", string_names[s])).color(GlassPalette::TEXT_MUTED));
                    for (i, step) in ex.steps.iter().enumerate() {
                        let color = match self.step_feedback.get(i).copied().unwrap_or(NoteFeedback::Pending) {
                            NoteFeedback::Green => GlassPalette::ACCENT_GREEN,
                            NoteFeedback::Yellow => GlassPalette::ACCENT_YELLOW,
                            NoteFeedback::Red => GlassPalette::ACCENT_RED,
                            NoteFeedback::Pending => {
                                if i == self.current_step_idx {
                                    GlassPalette::TEXT_PRIMARY
                                } else {
                                    GlassPalette::TEXT_SECONDARY
                                }
                            }
                        };
                        if step.string_idx == s {
                            let txt = format!("{}{}", step.fret, step.symbol);
                            ui.monospace(RichText::new(format!("{:<4}", txt)).color(color).strong());
                        } else {
                            ui.monospace(RichText::new("----").color(Color32::from_rgba_premultiplied(255, 255, 255, 30)));
                        }
                    }
                });
            }

            ui.add_space(10.0);
            Frame::none()
                .fill(GlassPalette::GLASS_FILL_SOFT)
                .stroke(Stroke::new(0.8, GlassPalette::GLASS_BORDER))
                .rounding(Rounding::same(14.0))
                .inner_margin(Margin::same(10.0))
                .show(ui, |ui| {
                    ui.label(RichText::new("AI Coach").small().strong().color(GlassPalette::ACCENT_GREEN));
                    ui.label(RichText::new(&self.last_coach_feedback).small().color(GlassPalette::TEXT_SECONDARY));
                });

            if let Some(new_bpm) = self.suggested_bpm {
                ui.add_space(6.0);
                if ui.button(format!("Acceptér +3 BPM ({} BPM)", new_bpm)).clicked() {
                    self.metronome.bpm = new_bpm;
                    self.suggested_bpm = None;
                }
            }
        });
    }

    fn ui_metronome_card(&mut self, ui: &mut egui::Ui) {
        glass_card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Metronome & Burst").size(15.0).strong());
                if self.metronome.is_burst_bar() {
                    pill_badge(
                        ui,
                        "BURST",
                        GlassPalette::ACCENT_YELLOW,
                        Color32::from_rgba_premultiplied(245, 200, 75, 35),
                        GlassPalette::ACCENT_YELLOW,
                    );
                }
            });
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(format!("{} BPM", self.metronome.effective_bpm()))
                            .font(FontId::proportional(24.0))
                            .strong(),
                    );
                    ui.add(egui::Slider::new(&mut self.metronome.bpm, 40..=240).show_value(false));
                });

                ui.add_space(12.0);
                if animated_play_button(ui, self.metronome.is_running, self.metronome.beat_pulse).clicked() {
                    if self.metronome.is_running {
                        self.metronome.stop();
                    } else {
                        self.metronome.start();
                    }
                }

                ui.add_space(12.0);
                ui.vertical(|ui| {
                    animated_toggle(ui, &mut self.metronome.speed_burst_enabled);
                    ui.label(RichText::new("Speed Burst").small().color(GlassPalette::TEXT_MUTED));
                });
            });
        });
    }

    fn ui_exercises(&mut self, ui: &mut egui::Ui) {
        glass_card(ui, |ui| {
            ui.label(RichText::new("21 Færdiglavede Øvelser").size(16.0).strong());
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if ui.selectable_label(self.selected_technique.is_none(), "Alle").clicked() {
                    self.selected_technique = None;
                }
                for tech in Technique::ALL {
                    if ui.selectable_label(self.selected_technique == Some(tech), tech.short_label()).clicked() {
                        self.selected_technique = Some(tech);
                    }
                }
            });
        });
        ui.add_space(8.0);

        let mut to_open = None;
        for (idx, ex) in self.exercises.iter().enumerate() {
            if let Some(filter) = self.selected_technique {
                if ex.technique != filter {
                    continue;
                }
            }
            glass_card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&ex.title).strong());
                        ui.label(
                            RichText::new(format!(
                                "{} • {} • {}–{} BPM",
                                ex.technique.short_label(),
                                ex.difficulty.label(),
                                ex.default_bpm,
                                ex.target_bpm
                            ))
                            .small()
                            .color(GlassPalette::TEXT_MUTED),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Træn").clicked() {
                            to_open = Some(idx);
                        }
                    });
                });
            });
            ui.add_space(6.0);
        }
        if let Some(idx) = to_open {
            self.select_exercise(idx);
        }
    }

    fn ui_custom_builder(&mut self, ui: &mut egui::Ui) {
        glass_card(ui, |ui| {
            ui.label(RichText::new("Custom Lick Builder").size(16.0).strong());
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label("Navn:");
                ui.text_edit_singleline(&mut self.custom_title);
            });
            ui.add(egui::Slider::new(&mut self.custom_bpm, 40..=240).text("BPM"));
            ui.horizontal_wrapped(|ui| {
                for (i, n) in ["e", "B", "G", "D", "A", "E"].iter().enumerate() {
                    ui.selectable_value(&mut self.custom_string_idx, i, *n);
                }
            });
            ui.horizontal(|ui| {
                ui.label("Bånd:");
                ui.text_edit_singleline(&mut self.custom_fret);
            });
            ui.horizontal_wrapped(|ui| {
                for sym in ["Π", "V", "H", "P", "T", "b", "r", "~", "P.M.", "↘", "↗"] {
                    ui.selectable_value(&mut self.custom_symbol, sym.to_string(), sym);
                }
            });
            ui.horizontal(|ui| {
                if ui.button("Tilføj node").clicked() {
                    self.add_custom_step();
                }
                if ui.button("Gem Lick").clicked() {
                    self.save_custom_exercise();
                }
                if ui.button("Ryd").clicked() {
                    self.custom_steps.clear();
                }
            });
            ui.label(RichText::new(format!("Noder: {}", self.custom_steps.len())).small().color(GlassPalette::TEXT_MUTED));
        });
    }

    fn ui_daily_drill(&mut self, ui: &mut egui::Ui) {
        glass_card(ui, |ui| {
            ui.label(RichText::new("5-Minutters Daily Drill").size(16.0).strong());
            let remaining = if let Some(start) = self.drill_start {
                if self.drill_running {
                    self.drill_duration.saturating_sub(start.elapsed())
                } else {
                    self.drill_duration
                }
            } else {
                self.drill_duration
            };
            let mins = remaining.as_secs() / 60;
            let secs = remaining.as_secs() % 60;
            ui.add_space(12.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(format!("{:02}:{:02}", mins, secs)).font(FontId::proportional(44.0)).strong());
                if ui.button(if self.drill_running { "Stop Drill" } else { "Start 5-Min Drill" }).clicked() {
                    self.drill_running = !self.drill_running;
                    if self.drill_running {
                        self.drill_start = Some(Instant::now());
                    }
                }
            });
        });
    }

    fn ui_stats(&mut self, ui: &mut egui::Ui) {
        glass_card(ui, |ui| {
            ui.label(RichText::new("Statistik & BPM-Rekorder").size(16.0).strong());
            ui.label(
                RichText::new(format!("Gemte sessioner: {}", self.storage.sessions.len()))
                    .small()
                    .color(GlassPalette::TEXT_MUTED),
            );
            ui.add_space(8.0);
            for s in self.storage.sessions.iter().rev().take(12) {
                ui.label(format!(
                    "{} — {} BPM — {:.0}%",
                    s.exercise_title, s.bpm, s.accuracy_pct
                ));
                ui.label(RichText::new(&s.timestamp).small().color(GlassPalette::TEXT_MUTED));
                ui.add_space(4.0);
            }
        });
    }
}
