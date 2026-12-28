# Guitar Speed Coach (Rust — Minimalist Liquid Glass Edition)

En minimalistisk **Liquid Glass / iOS 27**-inspireret Rust-app bygget med `eframe`/`egui`, `cpal`, YIN pitch-detektion og glidende 60 FPS animationer.

## Design & Animationer
- **Minimalist Liquid Glass tema (`src/theme.rs`)**: Afrundede frosted glass-kort, ultra-tynde kanter og subtil ambient glow-baggrund.
- **Glidende animationer**:
  - Animeret spring/lerp-nål på den kromatiske bue-tuner (`IN TUNE` pulserer blødt ved ±3 cents).
  - Flydende bund-navigation (**floating pill tab bar**) med glidende aktiv-indikator.
  - Pulserende Play/Stop-knap i takt med metronomen og `Speed Burst`.
  - Glidende iOS-style toggle switch til **Speed Burst (3+1)**.

## Kør lokalt
```bash
cargo run --release
```

## Byg Android `.apk` via GitHub Actions
Push alle filerne til `main` på GitHub og download `GuitarSpeedCoachRust-Android.apk` under **Actions** -> **Artifacts**.
