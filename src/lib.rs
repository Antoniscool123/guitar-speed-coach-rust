pub mod liquid_glass;
pub mod app;
pub mod audio;
pub mod coach;
pub mod data;
pub mod metronome;
pub mod models;
pub mod storage;
pub mod theme;
pub mod tuner;

pub use app::GuitarCoachApp;

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;

    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    let options = eframe::NativeOptions {
        event_loop_builder: Some(Box::new(move |builder| {
            builder.with_android_app(app);
        })),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Guitar Speed Coach",
        options,
        Box::new(|cc| Ok(Box::new(GuitarCoachApp::new(cc)))),
    );
}
