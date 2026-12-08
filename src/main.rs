#![windows_subsystem = "windows"]
//! CineGraph rebuild: graphical plane kinematics (instantaneous centre of rotation), in Rust + egui.

mod model;
mod paint;
mod ui;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let mut shot: Option<String> = None;
    let mut open_file: Option<String> = None;
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--screenshot" && i + 1 < args.len() {
            shot = Some(args[i + 1].clone());
            i += 2;
            continue;
        }
        if !args[i].starts_with("--") {
            open_file = Some(args[i].clone());
        }
        i += 1;
    }

    let mut vp = egui::ViewportBuilder::default()
        .with_title("Cinématique graphique")
        .with_inner_size([816.0, 709.0])
        .with_min_inner_size([600.0, 520.0]);
    if let Some(icon) = ui::app_icon() {
        vp = vp.with_icon(icon);
    }
    if shot.is_some() {
        vp = vp.with_active(false);
        #[cfg(target_os = "windows")]
        {
            vp = vp.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }
    #[allow(unused_mut)]
    let mut options = eframe::NativeOptions {
        viewport: vp,
        centered: true,
        ..Default::default()
    };
    #[cfg(target_os = "macos")]
    if shot.is_some() {
        options.event_loop_builder = Some(Box::new(|b| {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            b.with_activate_ignoring_other_apps(false);
        }));
    }
    eframe::run_native(
        "Cinématique graphique",
        options,
        Box::new(move |cc| Ok(Box::new(ui::App::new(cc, shot, open_file)))),
    )
}
