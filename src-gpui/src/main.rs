#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod chart;
mod device;
mod document;
mod editor;
mod panels;
mod schema;
mod theme;

#[path = "../../src-tauri/src/services/backup.rs"]
mod backup;
#[path = "../../src-tauri/src/services/startup.rs"]
mod startup;

use gpui::{
    AnyView, App, AssetSource, Bounds, Context, Entity, QuitMode, Render, SharedString, Window,
    WindowBounds, WindowOptions, div, point, prelude::*, px, size,
};
use gpui_component::{Root, TitleBar};
use std::borrow::Cow;

const APP_NAME: &str = "synapse4-editor";

struct AppAssets;

struct Workspace {
    editor: Entity<editor::Editor>,
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let editor: AnyView = self.editor.clone().into();
        div()
            .relative()
            .size_full()
            // Closing a document changes the editor's root layout. Render it directly so
            // the empty state participates in layout without the view cache.
            .child(editor)
            .children(Root::render_sheet_layer(window, cx))
            .children(Root::render_dialog_layer(window, cx))
            .children(Root::render_notification_layer(window, cx))
    }
}

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        if path == "app-icon.ico" {
            return Ok(Some(Cow::Borrowed(include_bytes!(
                "../../src-tauri/icons/icon.ico"
            ))));
        }
        gpui_component_assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        gpui_component_assets::Assets.list(path)
    }
}

fn main() {
    let log = startup::StartupLog::initialize();
    log.record("initializing GPUI + gpui-component");
    let startup_path = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    gpui_platform::application()
        .with_assets(AppAssets)
        .run(move |cx: &mut App| {
            gpui_component::init(cx);
            theme::apply_obsidian_hardware_theme(cx);
            editor::bind_keys(cx);
            cx.set_quit_mode(QuitMode::LastWindowClosed);

            let work_area = cx.primary_display().map(|display| display.visible_bounds());
            if let Some(area) = work_area {
                log.record(&format!(
                    "display work area={}x{}",
                    f32::from(area.size.width),
                    f32::from(area.size.height),
                ));
            }
            let window_size = work_area.map_or(size(px(1240.), px(820.)), |area| {
                size(
                    px(1240_f32.min((f32::from(area.size.width) - 32.).max(400.))),
                    px(820_f32.min((f32::from(area.size.height) - 32.).max(300.))),
                )
            });
            let min_size = size(
                px(860_f32.min(f32::from(window_size.width))),
                px(580_f32.min(f32::from(window_size.height))),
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
                    titlebar: Some(TitleBar::title_bar_options()),
                    app_id: Some("io.synapse4.editor".into()),
                    ..Default::default()
                },
                move |window, cx| {
                    window.set_window_title(APP_NAME);
                    let viewport = window.viewport_size();
                    window_log.record(&format!(
                        "window viewport={}x{} scale={}",
                        f32::from(viewport.width),
                        f32::from(viewport.height),
                        window.scale_factor(),
                    ));
                    let editor = cx.new(|cx| editor::Editor::new(startup_path, window, cx));
                    let weak = editor.downgrade();
                    window.on_window_should_close(cx, move |window, cx| {
                        weak.update(cx, |editor, cx| editor.should_close(window, cx))
                            .unwrap_or(true)
                    });
                    editor.update(cx, |editor, cx| editor.focus(window, cx));
                    let workspace = cx.new(|_| Workspace { editor });
                    cx.new(|cx| Root::new(workspace, window, cx))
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
