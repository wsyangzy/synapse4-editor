use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use serde_json::Value;
use synapse4_core::{DecodedDocument, canonical::compute_profile_hash, codec};
use tauri::State;

use crate::services::backup::write_document;

pub fn has_profile_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            extension.eq_ignore_ascii_case("synapse4") || extension.eq_ignore_ascii_case("json")
        })
}

#[derive(Default)]
pub struct DocumentState {
    startup_file: Option<PathBuf>,
    save_lock: Mutex<()>,
}

impl DocumentState {
    pub fn from_args() -> Self {
        let startup_file = std::env::args_os()
            .skip(1)
            .map(PathBuf::from)
            .find(|path| has_profile_extension(path));
        Self {
            startup_file,
            ..Self::default()
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenFileResponse {
    path: String,
    file_name: String,
    document: DecodedDocument,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveResult {
    path: String,
    profile_hashes: Vec<String>,
}

#[tauri::command]
pub fn get_startup_file(state: State<'_, DocumentState>) -> Option<String> {
    state
        .startup_file
        .as_ref()
        .map(|path| path.to_string_lossy().into_owned())
}

#[tauri::command]
pub async fn open_synapse4_file(path: String) -> Result<OpenFileResponse, String> {
    read_document(path)
}

fn read_document(path: String) -> Result<OpenFileResponse, String> {
    let source = Path::new(&path);
    if !has_profile_extension(source) {
        return Err("请选择 .synapse4 或 .json 文件".to_owned());
    }
    let file_name = source
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let text = std::fs::read_to_string(source)
        .map_err(|error| format!("无法读取 {file_name}：{error}"))?;
    let document = decode_synapse4_content(text)?;
    Ok(OpenFileResponse {
        path,
        file_name,
        document,
    })
}

#[tauri::command]
pub fn decode_synapse4_content(content: String) -> Result<DecodedDocument, String> {
    codec::decode_synapse4_str(content.trim_start_matches('\u{feff}'))
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn save_synapse4_file(
    path: String,
    document: DecodedDocument,
    create_backup: bool,
    state: State<'_, DocumentState>,
) -> Result<SaveResult, String> {
    save_document(path, &document, create_backup, &state)
}

fn save_document(
    path: String,
    document: &DecodedDocument,
    create_backup: bool,
    state: &DocumentState,
) -> Result<SaveResult, String> {
    let raw = codec::to_raw_file(document).map_err(|error| error.to_string())?;
    let text = serde_json::to_vec_pretty(&raw).map_err(|error| error.to_string())?;
    let _guard = state.save_lock.lock().map_err(|error| error.to_string())?;
    write_document(Path::new(&path), &text, create_backup)
        .map_err(|error| format!("无法保存 {path}：{error}"))?;
    let profile_hashes = raw
        .profiles
        .into_iter()
        .map(|profile| profile.hash)
        .collect();
    Ok(SaveResult {
        path,
        profile_hashes,
    })
}

#[tauri::command]
pub fn recompute_profile_hash(profile_data: Value) -> String {
    compute_profile_hash(&profile_data)
}

#[tauri::command]
pub fn preview_synapse4(document: DecodedDocument) -> Result<String, String> {
    codec::encode_synapse4_pretty(&document).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn close_editor_window(window: tauri::Window) -> Result<(), String> {
    window.destroy().map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn opens_real_fixture_and_saves_signed_update_with_backup() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../fixtures/synapse4/mouse/v3p_1600×0.175.synapse4");
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("测试.synapse4");
        std::fs::copy(&fixture, &path).unwrap();
        let path_text = path.to_string_lossy().into_owned();
        let mut opened = read_document(path_text.clone()).unwrap();
        assert_eq!(opened.file_name, "测试.synapse4");
        assert!(opened.document.profiles[0].hash_valid);
        opened.document.profiles[0].data["pollingRate"] = json!(2000);
        let result = save_document(
            path_text.clone(),
            &opened.document,
            true,
            &DocumentState::default(),
        )
        .unwrap();
        let updated = read_document(path_text).unwrap().document;
        assert_eq!(updated.profiles[0].data["pollingRate"], 2000);
        assert_eq!(updated.profiles[0].original_hash, result.profile_hashes[0]);
        assert!(updated.profiles.iter().all(|profile| profile.hash_valid));
        assert_eq!(
            std::fs::read(dir.path().join("测试.synapse4.bak")).unwrap(),
            std::fs::read(fixture).unwrap(),
        );
    }

    #[test]
    fn saves_two_decimal_mouse_curves_with_updated_lut_and_signatures() {
        let directory = tempfile::tempdir().unwrap();
        for name in ["v3p_1600×0.175.synapse4", "v3p_1600×0.225.synapse4"] {
            let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../fixtures/synapse4/mouse")
                .join(name);
            let mut document = read_document(fixture.to_string_lossy().into_owned())
                .unwrap()
                .document;
            let original = document.clone();
            for profile in &mut document.profiles {
                let curve = &mut profile.data["dynamicSensitivity"];
                let points = serde_json::from_value(curve["points"].clone()).unwrap();
                // Serialize the command response, as the frontend IPC boundary does.
                let normalized = serde_json::to_value(
                    crate::commands::curve::normalize_curve_points(points).unwrap(),
                )
                .unwrap();
                curve["points"] = normalized["points"].clone();
                curve["customSensorAccelerations"] = normalized["lut"].clone();
            }

            let path = directory.path().join(name).to_string_lossy().into_owned();
            let saved =
                save_document(path.clone(), &document, false, &DocumentState::default()).unwrap();
            let reopened = read_document(path).unwrap().document;
            assert_eq!(reopened.product_id, original.product_id);
            assert_eq!(reopened.extra, original.extra);
            for (index, profile) in reopened.profiles.iter().enumerate() {
                assert!(profile.hash_valid);
                assert_eq!(profile.original_hash, saved.profile_hashes[index]);
                assert_ne!(
                    profile.original_hash,
                    original.profiles[index].original_hash
                );
                assert_eq!(profile.data, document.profiles[index].data);
                let curve = &profile.data["dynamicSensitivity"];
                assert_eq!(
                    curve["customSensorAccelerations"].as_array().unwrap().len(),
                    250
                );
                let points: Vec<synapse4_core::CurvePoint> =
                    serde_json::from_value(curve["points"].clone()).unwrap();
                for point in points {
                    assert_eq!(point.x, synapse4_core::spline::round2(point.x));
                    assert_eq!(point.y, synapse4_core::spline::round2(point.y));
                }
                let mut unchanged = profile.data.clone();
                unchanged["dynamicSensitivity"]["points"] =
                    original.profiles[index].data["dynamicSensitivity"]["points"].clone();
                unchanged["dynamicSensitivity"]["customSensorAccelerations"] = original.profiles
                    [index]
                    .data["dynamicSensitivity"]["customSensorAccelerations"]
                    .clone();
                assert_eq!(unchanged, original.profiles[index].data);
            }
        }
    }
}
