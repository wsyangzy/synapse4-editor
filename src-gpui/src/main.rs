#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod chart;
mod document;
mod editor;
mod field;
mod input;
mod theme;

#[path = "../../src-tauri/src/services/backup.rs"]
mod backup;
#[path = "../../src-tauri/src/services/startup.rs"]
mod startup;

use gpui::{
    App, AssetSource, Bounds, QuitMode, SharedString, TitlebarOptions, WindowBounds, WindowOptions,
    point, prelude::*, px, size,
};
use std::borrow::Cow;

struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        match path {
            "app-icon.ico" => Ok(Some(Cow::Borrowed(include_bytes!(
                "../../src-tauri/icons/icon.ico"
            )))),
            _ => Ok(None),
        }
    }

    fn list(&self, _path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

fn main() {
    let log = startup::StartupLog::initialize();
    log.record("initializing GPUI");
    let startup_path = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    gpui_platform::application()
        .with_assets(AppAssets)
        .run(move |cx: &mut App| {
            editor::bind_keys(cx);
            input::bind_keys(cx);
            cx.set_quit_mode(QuitMode::LastWindowClosed);
            let work_area = cx.primary_display().map(|display| display.visible_bounds());
            if let Some(area) = work_area {
                log.record(&format!(
                    "display work area={}x{}",
                    f32::from(area.size.width),
                    f32::from(area.size.height),
                ));
            }
            let window_size = work_area.map_or(size(px(1150.), px(780.)), |area| {
                size(
                    px(1150_f32.min((f32::from(area.size.width) - 32.).max(400.))),
                    px(780_f32.min((f32::from(area.size.height) - 32.).max(300.))),
                )
            });
            let min_size = size(
                px(790_f32.min(f32::from(window_size.width))),
                px(560_f32.min(f32::from(window_size.height))),
            );
            let bounds = work_area.map_or_else(
                || Bounds::centered(None, window_size, cx),
                |area| {
                    Bounds::new(
                        area.origin
                            + point(
                                (area.size.width - window_size.width) / 2.,
                                (area.size.height - window_size.height) / 2.,
                            ),
                        window_size,
                    )
                },
            );
            let window_log = log.clone();
            let opened = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(min_size),
                    titlebar: Some(TitlebarOptions {
                        title: Some("synapse4-editor".into()),
                        appears_transparent: true,
                        traffic_light_position: None,
                    }),
                    app_id: Some("io.synapse4.editor".into()),
                    ..Default::default()
                },
                move |window, cx| {
                    let viewport = window.viewport_size();
                    window_log.record(&format!(
                        "window viewport={}x{} scale={}",
                        f32::from(viewport.width),
                        f32::from(viewport.height),
                        window.scale_factor(),
                    ));
                    let editor = cx.new(|cx| editor::Editor::new(startup_path, cx));
                    let weak = editor.downgrade();
                    window.on_window_should_close(cx, move |window, cx| {
                        weak.update(cx, |editor, cx| editor.should_close(window, cx))
                            .unwrap_or(true)
                    });
                    editor.update(cx, |editor, cx| editor.focus(window, cx));
                    editor
                },
            );
            match opened {
                Ok(_) => {
                    log.record("GPUI window opened");
                    cx.activate(true);
                }
                Err(error) => {
                    log.record(&format!("GPUI window creation failed: {error:#}"));
                    cx.quit();
                }
            }
        });
}
