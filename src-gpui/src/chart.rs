use gpui::{Bounds, PathBuilder, Pixels, Point, Window, fill, point, px, rgb, size};
use serde_json::{Value, json};
use synapse4_core::{
    CurvePoint,
    spline::{self, MonotoneCubicSpline},
};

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
                area.origin + point(px(42.), px(18.)),
                size(area.size.width - px(64.), area.size.height - px(46.)),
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
                (distance <= 100.).then_some((index, distance))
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
    for i in 0..=6 {
        let x = area.left() + area.size.width * (i as f32 / 6.);
        window.paint_quad(fill(
            Bounds::new(point(x, area.top()), size(px(1.), area.size.height)),
            rgb(crate::theme::LINE),
        ));
    }
    for i in 0..=4 {
        let y = area.top() + area.size.height * (i as f32 / 4.);
        window.paint_quad(fill(
            Bounds::new(point(area.left(), y), size(area.size.width, px(1.))),
            rgb(crate::theme::LINE),
        ));
    }
    for (data, color, width) in [
        (reference, 0xf47230, 1.5),
        (points, crate::theme::CURVE, 2.5),
    ] {
        if let Ok(spline) = MonotoneCubicSpline::new(data) {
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
    for (index, &sample) in points.iter().enumerate() {
        let center = plot.screen(sample);
        let highlighted = selected == Some(index) || hover == Some(index);
        let radius = if highlighted { px(7.) } else { px(5.) };
        let bounds = Bounds::new(
            center - point(radius, radius),
            size(radius * 2., radius * 2.),
        );
        window.paint_quad(
            fill(
                bounds,
                rgb(if highlighted {
                    crate::theme::TEXT
                } else {
                    crate::theme::CURVE
                }),
            )
            .corner_radii(radius),
        );
        let inner = radius - px(2.);
        let bounds = Bounds::new(center - point(inner, inner), size(inner * 2., inner * 2.));
        window.paint_quad(fill(bounds, rgb(crate::theme::SURFACE)).corner_radii(inner));
    }
}
