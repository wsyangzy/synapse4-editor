use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, canvas, div,
    prelude::FluentBuilder as _, px, rgb,
};
use gpui_component::{
    Disableable as _, IconName, Sizable as _,
    button::{Button, ButtonVariants as _},
    scroll::ScrollableElement as _,
    switch::Switch,
};
use serde_json::{Value, json};
use synapse4_core::CurvePoint;

use crate::{
    chart::{self, CURVE_PATH, MODE_CUSTOM, Plot},
    editor::Editor,
    panels::{drawers, generic_fields},
    theme,
};

pub fn render(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let Some(curve) = profile.pointer(CURVE_PATH) else {
        return div().into_any_element();
    };
    let points = editor
        .drag
        .as_ref()
        .map(|d| d.preview.clone())
        .unwrap_or_else(|| chart::points(curve));
    let reference = Vec::new();
    let paint_points = points.clone();
    let (x_max, y_max) = chart::extents(&points, &reference);
    let selected = editor.selected_point;
    let hover = editor.hover_point;
    let plot_cell = editor.plot.clone();
    let mode_value = curve.get("mode").and_then(Value::as_u64);
    let can_edit = mode_value == Some(MODE_CUSTOM);
    let state = curve.get("state").and_then(Value::as_u64);
    let has_lut_samples = has_renderable_lut_samples(curve);
    let expanded = editor.curve_expanded;

    let active_pt = hover
        .or(selected)
        .and_then(|idx| points.get(idx).copied().map(|p| (idx, p)));
    let telemetry = active_pt.map_or_else(
        || "悬浮或点击控制点查看坐标 · 自定义模式可拖拽与双击插入".to_owned(),
        |(idx, p)| format!("P{idx}   速度 {:.2} counts/ms   倍率 {:.2}×", p.x, p.y),
    );

    let mode_choices = mode_value.map(|mode| {
        div().flex().flex_wrap().gap_3().w_full().children(
            [(0, "经典"), (1, "自然"), (2, "跳跃"), (3, "自定义")]
                .into_iter()
                .map(|(value, label)| {
                    theme::polling_box(format!("curve-mode-{value}"), label, mode == value)
                        .min_w(px(120.))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            if let Some(mut next) = this.curve().cloned() {
                                next["mode"] = json!(value);
                                this.selected_point = None;
                                this.hover_point = None;
                                this.drag = None;
                                this.apply(CURVE_PATH, next, window, cx);
                            }
                        }))
                }),
        )
    });

    let right_controls = div().flex().items_center().gap_2().child(
        div()
            .id("curve-expand-trigger")
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.commit_inline_edit(window, cx);
                    // 外部关闭和按钮切换在同一次按下事件中处理。
                    this.curve_expanded = !expanded;
                    cx.notify();
                }),
            )
            .child(
                Button::new("curve-expand-btn")
                    .label(if expanded {
                        "收起精调表"
                    } else {
                        "展开精调表"
                    })
                    .xsmall()
                    .outline(),
            ),
    );

    let canvas_height = px(360.);
    let y_ticks = [y_max, y_max * 0.75, y_max * 0.5, y_max * 0.25, 0.0];
    let x_ticks = [0.0, x_max / 3.0, x_max * 2.0 / 3.0, x_max];

    let plot_box = div()
        .relative()
        .w_full()
        .h(canvas_height)
        .rounded(px(6.))
        .border_1()
        .border_color(rgb(theme::BORDER_STRONG))
        .bg(rgb(theme::BG_CHROME))
        .on_mouse_down(MouseButton::Left, cx.listener(Editor::chart_down))
        .on_mouse_move(cx.listener(Editor::chart_move))
        .on_mouse_up(MouseButton::Left, cx.listener(Editor::chart_up))
        .on_mouse_up_out(MouseButton::Left, cx.listener(Editor::chart_up))
        .child(
            canvas(
                move |bounds, _, _| {
                    let plot = Plot::new(bounds, x_max, y_max);
                    plot_cell.set(Some(plot));
                    plot
                },
                move |_, plot, window, _| {
                    chart::paint(plot, &paint_points, &reference, selected, hover, window)
                },
            )
            .size_full(),
        )
        .child(
            div()
                .absolute()
                .left(px(6.))
                .top(px(10.))
                .bottom(px(24.))
                .w(px(36.))
                .flex()
                .flex_col()
                .justify_between()
                .children(y_ticks.into_iter().map(|v| {
                    div()
                        .font_family("Cascadia Mono")
                        .text_size(px(10.))
                        .text_color(rgb(theme::TEXT_MUTED))
                        .child(format!("{v:.1}×"))
                })),
        )
        .child(
            div()
                .absolute()
                .left(px(44.))
                .right(px(14.))
                .bottom(px(6.))
                .flex()
                .justify_between()
                .children(x_ticks.into_iter().map(|v| {
                    div()
                        .font_family("Cascadia Mono")
                        .text_size(px(10.))
                        .text_color(rgb(theme::TEXT_MUTED))
                        .child(format!("{v:.0}"))
                })),
        )
        .child(
            div()
                .absolute()
                .right_3()
                .top_2()
                .px_2()
                .py(px(3.))
                .rounded(px(4.))
                .border_1()
                .border_color(rgb(theme::BORDER_SUBTLE))
                .bg(rgb(theme::BG_PANEL))
                .font_family("Cascadia Mono")
                .text_size(px(10.5))
                .text_color(rgb(if active_pt.is_some() {
                    theme::RAZER_GREEN
                } else {
                    theme::TEXT_SECONDARY
                }))
                .child(telemetry),
        );

    let bottom_bar = div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_2()
        .mt_2()
        .child(
            div()
                .font_family("Cascadia Mono")
                .text_size(px(11.))
                .text_color(rgb(theme::TEXT_MUTED))
                .child(format!(
                    "{} 个控制点 · Fritsch-Carlson 单调样条 → 250 点查找表",
                    points.len()
                )),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    Button::new("curve-lut-btn")
                        .label("250 点采样表")
                        .xsmall()
                        .outline()
                        .disabled(!has_lut_samples)
                        .on_click(cx.listener(|this, _, window, cx| {
                            drawers::open_lut_sheet(this, window, cx);
                        })),
                )
                .when(can_edit, |row| {
                    row.child(
                        Button::new("curve-norm-btn")
                            .label("规整 0.01")
                            .xsmall()
                            .outline()
                            .on_click(cx.listener(|this, _, window, cx| {
                                if let Some(c) = this.curve() {
                                    let res = chart::normalize(c);
                                    this.apply_curve(res, window, cx);
                                }
                            })),
                    )
                }),
        );

    let main_content = div()
        .relative()
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .child(plot_box)
        .when(expanded, |pane| {
            let table = render_points_table(editor, &points, can_edit, window, cx);
            pane.child(bottom_bar).child(
                div()
                    .id("curve-points-overlay")
                    // 精调表脱离布局流，避免展开或选点时改变画布坐标。
                    .absolute()
                    .top(px(44.))
                    .right_3()
                    .w(px(330.))
                    .max_w_full()
                    .occlude()
                    .shadow_md()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_mouse_down_out(cx.listener(|this, _, window, cx| {
                        this.commit_inline_edit(window, cx);
                        this.curve_expanded = false;
                        cx.notify();
                    }))
                    .child(table),
            )
        });

    let mut handled = Vec::new();
    if mode_value.is_some() {
        handled.push("mode");
    }
    if state.is_some() {
        handled.push("state");
    }
    if points_are_rendered(curve) {
        handled.push("points");
    }
    if has_lut_samples {
        handled.push("customSensorAccelerations");
    }
    let panel_body = div()
        .flex()
        .flex_col()
        .gap_4()
        .when_some(mode_choices, |body, choices| body.child(choices))
        .child(main_content)
        .children(generic_fields::render_unmapped_children(
            editor, curve, CURVE_PATH, &handled, window, cx,
        ));
    theme::driver_panel(
        "动态灵敏度",
        state.map(|state| {
            Switch::new("curve-enable")
                .checked(state == 1)
                .small()
                .on_click(cx.listener(|this, checked: &bool, window, cx| {
                    if let Some(mut next) = this.curve().cloned() {
                        next["state"] = json!(if *checked { 1 } else { 0 });
                        this.apply(CURVE_PATH, next, window, cx);
                    }
                }))
                .into_any_element()
        }),
        Some(right_controls.into_any_element()),
        Some("选择你喜欢的鼠标速度响应曲线或自定义加速输出。".into()),
        panel_body.into_any_element(),
        window,
        cx,
    )
    .into_any_element()
}

fn points_are_rendered(curve: &Value) -> bool {
    let mode = chart::mode(curve);
    if (0..MODE_CUSTOM).contains(&mode) {
        return false;
    }
    curve
        .get("points")
        .and_then(Value::as_array)
        .is_some_and(|points| {
            !points.is_empty()
                && points
                    .iter()
                    .all(|point| serde_json::from_value::<CurvePoint>(point.clone()).is_ok())
        })
}

fn has_renderable_lut_samples(curve: &Value) -> bool {
    curve
        .get("customSensorAccelerations")
        .and_then(Value::as_array)
        .is_some_and(|samples| {
            !samples.is_empty() && samples.iter().all(|sample| sample.as_f64().is_some())
        })
}

fn render_points_table(
    editor: &mut Editor,
    points: &[CurvePoint],
    can_edit: bool,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let selected = editor.selected_point;
    let header = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .pb_2()
        .border_b_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::TEXT_PRIMARY))
                .child("控制点精确数值表"),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(
                    Button::new("pt-add")
                        .icon(IconName::Plus)
                        .label("加点")
                        .xsmall()
                        .outline()
                        .disabled(!can_edit || points.len() >= 8)
                        .on_click(cx.listener(|this, _, window, cx| {
                            let pt = this
                                .curve()
                                .map(chart::points)
                                .and_then(|pts| pts.get(pts.len().saturating_sub(2)).copied())
                                .unwrap_or(CurvePoint { x: 20., y: 1. });
                            this.add_point(
                                CurvePoint {
                                    x: pt.x + 10.,
                                    y: pt.y,
                                },
                                window,
                                cx,
                            );
                        })),
                )
                .child(
                    Button::new("pt-del")
                        .icon(IconName::Delete)
                        .xsmall()
                        .ghost()
                        .disabled(!can_edit || selected.is_none_or(|i| i == 0) || points.len() <= 2)
                        .on_click(cx.listener(|this, _, window, cx| this.remove_point(window, cx))),
                )
                .child(
                    Button::new("pt-close")
                        .label("收起")
                        .xsmall()
                        .ghost()
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.commit_inline_edit(window, cx);
                            this.curve_expanded = false;
                            cx.notify();
                        })),
                ),
        );

    let rows = points
        .iter()
        .enumerate()
        .map(|(idx, &pt)| {
            let is_sel = selected == Some(idx);
            let x_path = format!("{CURVE_PATH}/points/{idx}/x");
            let y_path = format!("{CURVE_PATH}/points/{idx}/y");
            let x_el = if can_edit && idx > 0 {
                editor.render_inline_or_value(
                    &x_path,
                    format!("{:.2}", pt.x),
                    format!("{:.2}", pt.x),
                    px(68.),
                    window,
                    cx,
                )
            } else {
                div()
                    .font_family("Cascadia Mono")
                    .text_size(px(11.5))
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child(format!("{:.2}", pt.x))
                    .into_any_element()
            };
            let y_el = if can_edit {
                editor.render_inline_or_value(
                    &y_path,
                    format!("{:.2}×", pt.y),
                    format!("{:.2}", pt.y),
                    px(68.),
                    window,
                    cx,
                )
            } else {
                div()
                    .font_family("Cascadia Mono")
                    .text_size(px(11.5))
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child(format!("{:.2}×", pt.y))
                    .into_any_element()
            };

            div()
                .id(format!("pt-row-{idx}"))
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .px_2()
                .py(px(6.))
                .rounded(px(4.))
                .border_b_1()
                .border_color(rgb(theme::BORDER_SUBTLE))
                .when(is_sel, |row| row.bg(rgb(theme::RAZER_GREEN_TINT)))
                .cursor_pointer()
                .hover(|s| s.bg(rgb(theme::BG_HOVER)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.selected_point = Some(idx);
                    cx.notify();
                }))
                .child(
                    div()
                        .w(px(52.))
                        .font_family("Cascadia Mono")
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(if is_sel {
                            theme::RAZER_GREEN
                        } else {
                            theme::TEXT_MUTED
                        }))
                        .child(if idx == 0 {
                            "P0 起点".to_owned()
                        } else {
                            format!("P{idx}")
                        }),
                )
                .child(x_el)
                .child(y_el)
        })
        .collect::<Vec<_>>();

    div()
        .flex()
        .flex_col()
        .min_h_0()
        .max_h(px(304.))
        .overflow_hidden()
        .gap_2()
        .p_3()
        .rounded(px(6.))
        .border_1()
        .border_color(rgb(theme::BORDER_SUBTLE))
        .bg(rgb(theme::BG_CONTROL))
        .child(header)
        .when(!can_edit, |col| {
            col.child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child("当前为官方预设曲线，切换「自定义」即可直接编辑坐标。"),
            )
        })
        .child(
            div()
                .id("curve-points-list")
                .h(px((points.len() as f32 * 40.).min(232.)))
                .overflow_y_scrollbar()
                .children(rows),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{has_renderable_lut_samples, points_are_rendered};

    #[test]
    fn curve_points_are_hidden_from_generic_rows_only_when_the_chart_uses_them() {
        assert!(points_are_rendered(&json!({
            "mode": 3,
            "points": [{ "x": 0.0, "y": 1.0 }, { "x": 100.0, "y": 2.0 }]
        })));
        assert!(!points_are_rendered(&json!({
            "mode": 3,
            "points": [{ "x": 0.0 }, { "x": 100.0, "y": 2.0 }]
        })));
        assert!(!points_are_rendered(&json!({
            "mode": 1,
            "points": [{ "x": 0.0, "y": 1.0 }]
        })));
    }

    #[test]
    fn lut_sheet_requires_nonempty_numeric_samples() {
        assert!(has_renderable_lut_samples(&json!({
            "customSensorAccelerations": [0.0, 0.5, 1.0]
        })));
        assert!(!has_renderable_lut_samples(
            &json!({ "customSensorAccelerations": [] })
        ));
        assert!(!has_renderable_lut_samples(&json!({
            "customSensorAccelerations": [null, 1.0]
        })));
    }
}
