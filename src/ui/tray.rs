use tray_icon::TrayIconBuilder;

pub fn spawn_tray() {
    let icon = create_icon();
    let _tray = TrayIconBuilder::new()
        .with_icon(icon)
        .with_tooltip("Audio Guardian Rust")
        .build()
        .expect("Failed to create tray icon");
}

fn create_icon() -> tray_icon::Icon {
    let size: u32 = 32;
    let mut pixels = Vec::with_capacity((size * size * 4) as usize);
    for _ in 0..(size * size) {
        pixels.extend_from_slice(&[0, 122, 204, 255]);
    }
    tray_icon::Icon::from_rgba(pixels, size, size).unwrap()
}
