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
    let mut options = eframe::NativeOptions {
        viewport: vp,
        centered: true,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    #[cfg(target_os = "macos")]
    if shot.is_some() {
        options.event_loop_builder = Some(Box::new(|b| {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            b.with_activate_ignoring_other_apps(false);
        }));
    }

    // OpenGL first. Some PCs have no usable OpenGL driver (remote desktop, virtual machines,
    // basic display driver): the program then starts with wgpu (DirectX 12 / Vulkan) instead.
    // If neither works, the reason is shown rather than nothing.
    let first = run(options.clone(), shot.clone(), open_file.clone());
    let Err(gl_err) = first else { return Ok(()) };
    options.renderer = eframe::Renderer::Wgpu;
    options.wgpu_options = wgpu_options();
    let second = run(options, shot, open_file);
    if let Err(wgpu_err) = &second {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Cinématique graphique")
            .set_description(format!(
                "Cinématique graphique ne peut pas ouvrir sa fenêtre : la carte graphique de ce PC n'est pas prise en charge.\n\nOpenGL : {gl_err}\nwgpu : {wgpu_err}"
            ))
            .show();
    }
    second
}

fn run(options: eframe::NativeOptions, shot: Option<String>, open_file: Option<String>) -> eframe::Result<()> {
    eframe::run_native(
        "Cinématique graphique",
        options,
        Box::new(move |cc| Ok(Box::new(ui::App::new(cc, shot, open_file)))),
    )
}

/// egui asks wgpu for 8192-pixel textures, which smaller GPUs refuse (7680 on a Raspberry Pi 5):
/// ask only for what this GPU can do.
fn wgpu_options() -> eframe::egui_wgpu::WgpuConfiguration {
    use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetup};
    use eframe::wgpu;
    let mut config = WgpuConfiguration::default();
    if let WgpuSetup::CreateNew(setup) = &mut config.wgpu_setup {
        setup.device_descriptor = std::sync::Arc::new(|adapter| wgpu::DeviceDescriptor {
            label: Some("CineGraph wgpu device"),
            required_features: wgpu::Features::default(),
            required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
            memory_hints: wgpu::MemoryHints::default(),
        });
    }
    config
}
