use gpui::{Bounds, PathBuilder, Pixels, Point, Window, fill, point, px, rgb, rgba, size};
use serde_json::{Value, json};
use synapse4_core::{
    CurvePoint,
    spline::{self, MonotoneCubicSpline},
};

use crate::theme;

pub const MODE_CUSTOM: u64 = 3;
pub const CURVE_PATH: &str = "/dynamicSensitivity";

#[derive(Clone, Copy)]
pub struct Plot {
    pub bounds: Bounds<Pixels>,
    pub x_max: f64,
    pub y_max: f64,
}

impl Plot {
    pub fn new(area: Bounds<Pixels>, x_max: f64, y_max: f64) -> Self {
        Self {
            bounds: Bounds::new(
                area.origin + point(px(46.), px(16.)),
                size(
                    (area.size.width - px(64.)).max(px(60.)),
                    (area.size.height - px(44.)).max(px(60.)),
                ),
            ),
            x_max,
            y_max,
        }
    }

    pub fn screen(self, sample: CurvePoint) -> Point<Pixels> {
        self.bounds.origin
            + point(
                self.bounds.size.width * (sample.x / self.x_max) as f32,
                self.bounds.size.height * (1. - sample.y / self.y_max) as f32,
            )
    }

    pub fn sample(self, cursor: Point<Pixels>) -> CurvePoint {
        let offset = cursor - self.bounds.origin;
        CurvePoint {
            x: f64::from(offset.x / self.bounds.size.width) * self.x_max,
            y: (1. - f64::from(offset.y / self.bounds.size.height)) * self.y_max,
        }
    }

    pub fn hit(self, points: &[CurvePoint], cursor: Point<Pixels>) -> Option<usize> {
        points
            .iter()
            .enumerate()
            .filter_map(|(index, &sample)| {
                let offset = self.screen(sample) - cursor;
                let x = f32::from(offset.x);
                let y = f32::from(offset.y);
                let distance = x * x + y * y;
                (distance <= 144.).then_some((index, distance))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index)
    }
}

pub fn mode(value: &Value) -> u64 {
    value["mode"].as_u64().unwrap_or(MODE_CUSTOM)
}

pub fn items(value: &Value) -> Vec<Value> {
    value["points"].as_array().cloned().unwrap_or_default()
}

pub fn points(value: &Value) -> Vec<CurvePoint> {
    if let Some(preset) = spline::official_presets()
        .into_iter()
        .find(|preset| u64::from(preset.mode) == mode(value))
    {
        return preset.points;
    }
    items(value)
        .iter()
        .map(decode)
        .collect::<Result<_, _>>()
        .unwrap_or_default()
}

fn decode(value: &Value) -> Result<CurvePoint, String> {
    serde_json::from_value(value.clone()).map_err(|_| "控制点坐标无效，请检查原始 JSON".into())
}

pub fn extents(points: &[CurvePoint], reference: &[CurvePoint]) -> (f64, f64) {
    let (x, y) = points
        .iter()
        .chain(reference)
        .fold((55_f64, 1.4_f64), |(x, y), p| (x.max(p.x), y.max(p.y)));
    (((x + 5.) / 15.).ceil() * 15., ((y + 0.1) * 2.).ceil() / 2.)
}

pub fn moved(points: &[CurvePoint], index: usize, point: CurvePoint) -> Option<CurvePoint> {
    let old = *points.get(index)?;
    let left = if index == 0 {
        0.
    } else {
        (points[index - 1].x * 100.).floor() / 100. + 0.01
    };
    let right = points
        .get(index + 1)
        .map_or(350., |p| (p.x * 100.).ceil() / 100. - 0.01);
    let x = if index == 0 || left > right || spline::round2(point.x) == spline::round2(old.x) {
        old.x
    } else {
        spline::round2(spline::round2(point.x).clamp(left, right))
    };
    let y = if spline::round2(point.y) == spline::round2(old.y) {
        old.y
    } else {
        spline::round2(point.y).clamp(0.1, 5.)
    };
    Some(CurvePoint { x, y })
}

pub fn recompile(value: &Value, items: Vec<Value>) -> Result<Value, String> {
    let points = items.iter().map(decode).collect::<Result<Vec<_>, _>>()?;
    let lut = spline::compute_lut_250(&points).map_err(|error| error.to_string())?;
    let mut curve = value.clone();
    curve["points"] = Value::Array(items);
    curve["customSensorAccelerations"] = json!(lut);
    curve["mode"] = json!(MODE_CUSTOM);
    Ok(curve)
}

pub fn normalize(value: &Value) -> Result<Value, String> {
    let mut items = items(value);
    if items.len() > 35_001 {
        return Err("控制点数量超出支持范围".into());
    }
    let mut pairs = items
        .drain(..)
        .map(|item| decode(&item).map(|point| (point, item)))
        .collect::<Result<Vec<_>, _>>()?;
    pairs.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
    let points = pairs.iter().map(|(point, _)| *point).collect::<Vec<_>>();
    let adjusted = spline::normalize_points_2dp(&points);
    let items = pairs
        .into_iter()
        .zip(adjusted)
        .map(|((_, mut item), point)| {
            item["x"] = json!(point.x);
            item["y"] = json!(point.y);
            item
        })
        .collect();
    recompile(value, items)
}

pub fn paint(
    plot: Plot,
    points: &[CurvePoint],
    reference: &[CurvePoint],
    selected: Option<usize>,
    hover: Option<usize>,
    window: &mut Window,
) {
    let area = plot.bounds;

    // 垂直网格线（6 等分）
    for i in 0..=6 {
        let x = area.left() + area.size.width * (i as f32 / 6.);
        window.paint_quad(fill(
            Bounds::new(point(x, area.top()), size(px(1.), area.size.height)),
            rgb(if i == 0 { 0x2a313b } else { 0x1a1f26 }),
        ));
    }
    // 水平网格线（4 等分）
    for i in 0..=4 {
        let y = area.top() + area.size.height * (i as f32 / 4.);
        window.paint_quad(fill(
            Bounds::new(point(area.left(), y), size(area.size.width, px(1.))),
            rgb(if i == 4 { 0x2a313b } else { 0x1a1f26 }),
        ));
    }

    // 1.0× 基准参考线（高亮暗灰标尺）
    if plot.y_max >= 1.0 {
        let y1 = plot.screen(CurvePoint { x: 0., y: 1.0 }).y;
        window.paint_quad(fill(
            Bounds::new(point(area.left(), y1), size(area.size.width, px(1.))),
            rgba(0x44d62c38),
        ));
    }

    // 悬停/选中控制点十字引导线
    if let Some(idx) = hover.or(selected)
        && let Some(&pt) = points.get(idx)
    {
        let center = plot.screen(pt);
        window.paint_quad(fill(
            Bounds::new(point(center.x, area.top()), size(px(1.), area.size.height)),
            rgba(0x44d62c55),
        ));
        window.paint_quad(fill(
            Bounds::new(point(area.left(), center.y), size(area.size.width, px(1.))),
            rgba(0x44d62c55),
        ));
    }

    let main_spline = MonotoneCubicSpline::new(points).ok();

    // 主曲线下方半透明琥珀面积填充
    if let Some(spline) = &main_spline {
        let mut fill_path = PathBuilder::fill();
        let bottom_y = area.bottom();
        for i in 0..=120 {
            let x = plot.x_max * f64::from(i) / 120.;
            let p = plot.screen(CurvePoint {
                x,
                y: spline.eval(x),
            });
            if i == 0 {
                fill_path.move_to(point(p.x, bottom_y));
            }
            fill_path.line_to(p);
        }
        fill_path.line_to(point(area.right(), bottom_y));
        fill_path.close();
        if let Ok(built) = fill_path.build() {
            window.paint_path(built, rgba(0xf59e0b1c));
        }
    }

    // 参考曲线与主曲线描边
    let reference_spline = MonotoneCubicSpline::new(reference).ok();
    for (spline, color, width) in [
        (reference_spline.as_ref(), 0x64748b, 1.5),
        (main_spline.as_ref(), theme::CURVE_AMBER, 2.4),
    ] {
        if let Some(spline) = spline {
            let mut path = PathBuilder::stroke(px(width));
            for i in 0..=200 {
                let x = plot.x_max * f64::from(i) / 200.;
                let p = plot.screen(CurvePoint {
                    x,
                    y: spline.eval(x),
                });
                if i == 0 {
                    path.move_to(p);
                } else {
                    path.line_to(p);
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, rgb(color));
            }
        }
    }

    // 控制点渲染（选中/悬浮带雷蛇绿外环光晕）
    for (index, &sample) in points.iter().enumerate() {
        let center = plot.screen(sample);
        let highlighted = selected == Some(index) || hover == Some(index);
        if highlighted {
            let halo = px(11.);
            let bounds = Bounds::new(center - point(halo, halo), size(halo * 2., halo * 2.));
            window.paint_quad(fill(bounds, rgba(0x44d62c30)).corner_radii(halo));
        }
        let radius = if highlighted { px(6.5) } else { px(4.5) };
        let bounds = Bounds::new(
            center - point(radius, radius),
            size(radius * 2., radius * 2.),
        );
        window.paint_quad(
            fill(
                bounds,
                rgb(if highlighted {
                    theme::RAZER_GREEN
                } else {
                    theme::CURVE_AMBER
                }),
            )
            .corner_radii(radius),
        );
        let inner = radius - px(2.);
        let bounds = Bounds::new(center - point(inner, inner), size(inner * 2., inner * 2.));
        window.paint_quad(fill(bounds, rgb(theme::BG_CHROME)).corner_radii(inner));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moved_keeps_monotonic_x_and_clamps_origin_x() {
        let pts = vec![
            CurvePoint { x: 0.0, y: 1.0 },
            CurvePoint { x: 20.0, y: 1.2 },
            CurvePoint { x: 80.0, y: 1.5 },
        ];
        let origin = moved(&pts, 0, CurvePoint { x: 10.0, y: 1.1 }).unwrap();
        assert_eq!(origin.x, 0.0);
        assert_eq!(origin.y, 1.1);

        let mid = moved(&pts, 1, CurvePoint { x: 99.0, y: 1.3 }).unwrap();
        assert!(mid.x < 80.0);
        assert_eq!(mid.y, 1.3);
    }

    #[test]
    fn recompile_generates_250_lut_entries() {
        let base = json!({
            "state": 1,
            "mode": 3,
            "points": [],
            "customSensorAccelerations": []
        });
        let start = json!({"x": 0.0, "y": 1.0});
        let end = json!({"x": 100.0, "y": 1.6});
        let updated = recompile(&base, vec![start, end]).unwrap();
        let lut = &updated["customSensorAccelerations"];
        assert_eq!(lut.as_array().unwrap().len(), 250);
        assert_eq!(updated["mode"], MODE_CUSTOM);
    }
}
