mod commands;
mod services;

use commands::{curve, document};
use services::startup::StartupLog;

pub fn run() -> tauri::Result<()> {
    let log = StartupLog::initialize();
    log.record(&format!("WebView2 runtime: {:?}", tauri::webview_version()));
    let page_log = log.clone();
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .manage(document::DocumentState::from_args())
        .on_page_load(move |webview, payload| {
            page_log.record(&format!(
                "webview={} page={:?}",
                webview.label(),
                payload.event()
            ));
        })
        .invoke_handler(tauri::generate_handler![
            document::get_startup_file,
            document::open_synapse4_file,
            document::decode_synapse4_content,
            document::save_synapse4_file,
            document::recompute_profile_hash,
            document::preview_synapse4,
            document::close_editor_window,
            curve::compute_curve_lut,
            curve::normalize_curve_points,
            curve::get_curve_presets,
        ])
        .build(tauri::generate_context!())
        .inspect_err(|error| log.record(&format!("application build failed: {error:?}")))?;
    log.record("application built");
    app.run(move |_handle, event| match event {
        tauri::RunEvent::Ready => log.record("application ready"),
        tauri::RunEvent::ExitRequested { code, .. } => {
            log.record(&format!("exit requested code={code:?}"));
        }
        tauri::RunEvent::Exit => log.record("application exited"),
        _ => {}
    });
    Ok(())
}
