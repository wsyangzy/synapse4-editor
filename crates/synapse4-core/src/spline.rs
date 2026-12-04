use serde::Serialize;

use crate::error::CoreError;
use crate::model::CurvePoint;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurvePreset {
    pub mode: u8,
    pub id: &'static str,
    pub label: &'static str,
    pub points: Vec<CurvePoint>,
}

pub fn official_presets() -> Vec<CurvePreset> {
    vec![
        CurvePreset {
            mode: 0,
            id: "classic",
            label: "经典",
            points: vec![
                CurvePoint { x: 0.0, y: 1.0 },
                CurvePoint { x: 20.0, y: 1.1 },
                CurvePoint { x: 40.0, y: 1.2 },
                CurvePoint { x: 70.0, y: 1.35 },
                CurvePoint { x: 100.0, y: 1.5 },
            ],
        },
        CurvePreset {
            mode: 1,
            id: "natural",
            label: "自然",
            points: vec![
                CurvePoint { x: 0.0, y: 1.0 },
                CurvePoint { x: 11.0, y: 1.45 },
                CurvePoint { x: 20.0, y: 1.5 },
                CurvePoint { x: 35.0, y: 1.5 },
                CurvePoint { x: 100.0, y: 1.5 },
            ],
        },
        CurvePreset {
            mode: 2,
            id: "jump",
            label: "跳跃",
            points: vec![
                CurvePoint { x: 0.0, y: 1.0 },
                CurvePoint { x: 9.0, y: 1.0 },
                CurvePoint { x: 21.0, y: 1.5 },
                CurvePoint { x: 24.0, y: 1.5 },
                CurvePoint { x: 100.0, y: 1.5 },
            ],
        },
    ]
}

pub fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn normalize_points_2dp(points: &[CurvePoint]) -> Vec<CurvePoint> {
    let mut sorted = points.to_vec();
    sorted.sort_by(|a, b| a.x.total_cmp(&b.x));
    let mut previous_tick = 0;
    let count = sorted.len();
    for (index, point) in sorted.iter_mut().enumerate() {
        if index == 0 {
            point.x = 0.0;
        } else {
            // Leave room for the remaining points near the upper bound.
            let max_tick = 35_000 - (count - index - 1) as i32;
            let tick = (point.x * 100.0).round() as i32;
            previous_tick = tick.min(max_tick).max(previous_tick + 1);
            point.x = f64::from(previous_tick) / 100.0;
        }
        point.y = round2(point.y).clamp(0.10, 5.00);
    }
    sorted
}

fn sign_zero(v: f64) -> i8 {
    if v > 0.0 {
        1
    } else if v < 0.0 {
        -1
    } else {
        0
    }
}

fn end_slope(h0: f64, h1: f64, d0: f64, d1: f64) -> f64 {
    let s = ((2.0 * h0 + h1) * d0 - h0 * d1) / (h0 + h1);
    if sign_zero(s) != sign_zero(d0) {
        return 0.0;
    }
    if sign_zero(d0) != sign_zero(d1) && s.abs() > (3.0 * d0).abs() {
        return 3.0 * d0;
    }
    s
}

/// 匹配 JS Math.round(x) 对非负数的语义（半值向 +∞ 舍入）
fn js_round_non_negative(x: f64) -> f64 {
    (x + 0.5).floor()
}

pub struct MonotoneCubicSpline {
    xs: Vec<f64>,
    ys: Vec<f64>,
    c0: Vec<f64>,
    c1: Vec<f64>,
    c2: Vec<f64>,
    c3: Vec<f64>,
}

impl MonotoneCubicSpline {
    pub fn new(points: &[CurvePoint]) -> Result<Self, CoreError> {
        if points.len() < 2 {
            return Err(CoreError::InvalidCurvePoints(points.len()));
        }
        let mut pts = points.to_vec();
        pts.sort_by(|a, b| a.x.total_cmp(&b.x));
        if pts
            .iter()
            .any(|p| !p.x.is_finite() || !p.y.is_finite() || p.x < 0.0)
            || pts.windows(2).any(|p| p[0].x == p[1].x)
        {
            return Err(CoreError::InvalidCurveCoordinates);
        }
        let n = pts.len();
        let xs: Vec<f64> = pts.iter().map(|p| p.x).collect();
        let ys: Vec<f64> = pts.iter().map(|p| p.y).collect();

        let mut h = Vec::with_capacity(n - 1);
        let mut d = Vec::with_capacity(n - 1);
        for i in 0..n - 1 {
            let hi = (xs[i + 1] - xs[i]).max(1e-9);
            h.push(hi);
            d.push((ys[i + 1] - ys[i]) / hi);
        }

        let mut t = vec![0.0; n];
        if n == 2 {
            t[0] = d[0];
            t[1] = d[0];
        } else {
            for i in 1..n - 1 {
                if d[i - 1].abs() < f64::EPSILON
                    || d[i].abs() < f64::EPSILON
                    || sign_zero(d[i]) != sign_zero(d[i - 1])
                {
                    t[i] = 0.0;
                } else {
                    let w1 = 2.0 * h[i] + h[i - 1];
                    let w2 = h[i] + 2.0 * h[i - 1];
                    t[i] = (w1 + w2) / (w1 / d[i - 1] + w2 / d[i]);
                }
            }
            t[0] = end_slope(h[0], h[1], d[0], d[1]);
            t[n - 1] = end_slope(h[n - 2], h[n - 3], d[n - 2], d[n - 3]);
        }

        let mut c0 = Vec::with_capacity(n - 1);
        let mut c1 = Vec::with_capacity(n - 1);
        let mut c2 = Vec::with_capacity(n - 1);
        let mut c3 = Vec::with_capacity(n - 1);
        for i in 0..n - 1 {
            c0.push(ys[i]);
            c1.push(t[i]);
            c2.push((3.0 * (ys[i + 1] - ys[i]) / h[i] - 2.0 * t[i] - t[i + 1]) / h[i]);
            c3.push((2.0 * (ys[i] - ys[i + 1]) / h[i] + t[i] + t[i + 1]) / (h[i] * h[i]));
        }

        Ok(Self {
            xs,
            ys,
            c0,
            c1,
            c2,
            c3,
        })
    }

    pub fn eval(&self, x: f64) -> f64 {
        let n = self.xs.len();
        if x <= self.xs[0] {
            return self.ys[0];
        }
        if x >= self.xs[n - 1] {
            return self.ys[n - 1];
        }
        let mut seg = 0usize;
        for i in (0..n - 1).rev() {
            if x >= self.xs[i] {
                seg = i;
                break;
            }
        }
        let dx = x - self.xs[seg];
        self.c0[seg] + dx * (self.c1[seg] + dx * (self.c2[seg] + dx * self.c3[seg]))
    }
}

pub fn compute_lut_250(points: &[CurvePoint]) -> Result<Vec<f64>, CoreError> {
    let spline = MonotoneCubicSpline::new(points)?;
    let last_x = *spline.xs.last().unwrap();
    let mut dense = Vec::with_capacity(1000);
    for k in 0..1000 {
        let x = (k as f64 * last_x) / 999.0;
        dense.push((x, spline.eval(x)));
    }
    let mut out = vec![0.0; 250];
    // The driver carries the last sampled multiplier through unsampled speeds.
    let mut last = spline.ys[0];
    for speed in 1..=250usize {
        let target = speed as f64;
        for &(xk, yk) in &dense {
            if js_round_non_negative(xk) == target {
                last = yk;
                break;
            }
            if xk > target {
                break;
            }
        }
        out[speed - 1] = last;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalization_reserves_distinct_ticks_at_upper_bound() {
        let points = normalize_points_2dp(&[
            CurvePoint { x: 0.002, y: 1.004 },
            CurvePoint { x: 349.996, y: 6.0 },
            CurvePoint { x: 349.999, y: 0.0 },
        ]);
        assert_eq!(
            points,
            [
                CurvePoint { x: 0.0, y: 1.0 },
                CurvePoint { x: 349.99, y: 5.0 },
                CurvePoint { x: 350.0, y: 0.1 },
            ]
        );
        assert_eq!(compute_lut_250(&points).unwrap().len(), 250);
    }
}
