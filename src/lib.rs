pub mod app;
pub mod audio;
pub mod coach;
pub mod data;
pub mod metronome;
pub mod models;
pub mod storage;
pub mod theme;
pub mod tuner;
pub mod ui;

pub use app::GuitarCoachApp;

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Guitar Speed Coach",
        options,
        Box::new(|cc| Ok(Box::new(GuitarCoachApp::new(cc)))),
    );
}
