use serde::Serialize;
use synapse4_core::{CurvePoint, spline};

#[derive(Serialize)]
pub struct NormalizedCurveResult {
    points: Vec<CurvePoint>,
    lut: Vec<f64>,
}

#[tauri::command]
pub fn compute_curve_lut(points: Vec<CurvePoint>) -> Result<Vec<f64>, String> {
    spline::compute_lut_250(&points).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn normalize_curve_points(points: Vec<CurvePoint>) -> Result<NormalizedCurveResult, String> {
    if points.len() > 35_001 || points.iter().any(|p| !p.x.is_finite() || !p.y.is_finite()) {
        return Err("控制点数量或坐标无效".to_owned());
    }
    let points = spline::normalize_points_2dp(&points);
    let lut = spline::compute_lut_250(&points).map_err(|error| error.to_string())?;
    Ok(NormalizedCurveResult { points, lut })
}

#[tauri::command]
pub fn get_curve_presets() -> Vec<spline::CurvePreset> {
    spline::official_presets()
}
