use std::sync::{Arc, OnceLock};

use gpui::{
    AnyElement, Context, Image, ImageFormat, IntoElement, ParentElement as _, PathBuilder,
    StatefulInteractiveElement as _, Styled as _, Window, canvas, div, img, point,
    prelude::FluentBuilder as _, px, rgb,
};
use gpui_component::{
    Sizable as _,
    button::{Button, ButtonVariants as _},
    radio::Radio,
};
use serde_json::{Value, json};

use crate::{
    editor::Editor,
    panels::{drawers, generic_fields, mouse_visual},
    theme,
};

static MOUSE_REFERENCE: OnceLock<Arc<Image>> = OnceLock::new();

pub fn render(
    editor: &mut Editor,
    profile: &Value,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let hypershift = editor.kb_hypershift;
    let layer_name = if hypershift { "Hypershift" } else { "标准" };
    let source = MOUSE_REFERENCE
        .get_or_init(|| {
            Arc::new(Image::from_bytes(
                ImageFormat::Png,
                include_bytes!("../../../fixtures/synapse4/driver_interface/mouse/鼠标-自定义.png")
                    .to_vec(),
            ))
        })
        .clone();
    let product = div()
        .relative()
        .flex_none()
        .w(px(160.))
        .h(px(280.))
        .child(mouse_visual::render(0., true));
    let labels = [
        ["左键单击", "滚轮单击", "鼠标按键 5", "鼠标按键 4"],
        ["右键单击", "向上滚动", "向下滚动", "向上循环灵敏度等级"],
    ]
    .into_iter()
    .enumerate()
    .map(|(side, labels)| {
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .children(labels.into_iter().map(|label| {
                let mappings = profile
                    .get("mappings")
                    .and_then(Value::as_array)
                    .map(|entries| {
                        entries
                            .iter()
                            .enumerate()
                            .filter(|(_, entry)| {
                                entry
                                    .get("isHyperShift")
                                    .and_then(Value::as_bool)
                                    .unwrap_or(false)
                                    == hypershift
                            })
                            .map(|(index, entry)| (index, entry.clone()))
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                let button = Button::new(format!("mouse-binding-{label}"))
                    .label(label)
                    .small()
                    .ghost()
                    .on_click(cx.listener(move |_, _, window, cx| {
                        if mappings.is_empty() {
                            theme::open_help_dialog(
                                format!("{layer_name} · {label}"),
                                "当前层未保存自定义映射。可在驱动中设置后重新导出。",
                                window,
                                cx,
                            );
                        } else {
                            let view = cx.entity();
                            let mappings = mappings.clone();
                            use gpui_component::WindowExt as _;
                            window.open_sheet(cx, move |sheet, _, _| {
                                let rows = mappings.iter().map(|(index, entry)| {
                                    let view = view.clone();
                                    let pointer = format!("/mappings/{index}");
                                    let value = entry.clone();
                                    let input_id = entry
                                        .get("inputID")
                                        .and_then(Value::as_str)
                                        .unwrap_or("未命名按键")
                                        .to_owned();
                                    let title = input_id.clone();
                                    Button::new(format!("mouse-layer-entry-{index}"))
                                        .label(input_id)
                                        .small()
                                        .outline()
                                        .on_click(move |_, window, cx| {
                                            view.update(cx, |this, cx| {
                                                drawers::open_json_editor_sheet(
                                                    this,
                                                    title.clone(),
                                                    pointer.clone(),
                                                    &value,
                                                    window,
                                                    cx,
                                                )
                                            });
                                        })
                                });
                                sheet
                                    .size(px(480.))
                                    .title(format!("{layer_name} · 按键映射"))
                                    .child(div().flex().flex_col().gap_2().children(rows))
                            });
                        }
                    }));
                let line = div().flex_1().h(px(1.)).bg(rgb(theme::BORDER_STRONG));
                let row = div().flex().items_center().h(px(70.)).min_w_0();
                if side == 0 {
                    row.child(button).child(line)
                } else {
                    row.child(line).child(button)
                }
            }))
    })
    .collect::<Vec<_>>();
    let mut labels = labels.into_iter();
    let left = labels.next().unwrap();
    let right = labels.next().unwrap();
    let layers = theme::pill_track()
        .child(
            theme::pill_item("mouse-normal", "标准", !hypershift).on_click(
                cx.listener(|this, _, window, cx| this.set_keyboard_layer(false, window, cx)),
            ),
        )
        .child(
            theme::pill_item("mouse-hypershift", "Hypershift", hypershift).on_click(
                cx.listener(|this, _, window, cx| this.set_keyboard_layer(true, window, cx)),
            ),
        );
    let visual = div()
        .flex()
        .flex_col()
        .items_center()
        .gap_5()
        .py_5()
        .w_full()
        .child(
            div()
                .flex()
                .items_start()
                .justify_center()
                .w_full()
                .max_w(px(800.))
                .child(left)
                .child(product)
                .child(right),
        )
        .child(layers)
        .child(
            div()
                .text_size(px(12.))
                .text_color(rgb(theme::TEXT_MUTED))
                .child("产品标签可查看当前层映射列表，具体按键以文件中的输入标识为准。"),
        );

    let mut body = div()
        .flex()
        .flex_col()
        .gap_4()
        .child("选择接收器上的 LED 指示灯所传达的信息。");
    let led_mode = profile.get("indicatorLedStatus").and_then(Value::as_i64);
    for (mode, title, description) in [
        (
            1,
            "连接状态",
            "只有当设备连接到接收器时才会点亮并保持白色常亮。",
        ),
        (
            2,
            "电池状态",
            "根据设备当前的电池电量，从绿色、黄色、橙色到红色逐渐变化。",
        ),
        (
            3,
            "仅电池警告",
            "始终保持熄灭，仅在设备需要充电时闪烁红色。",
        ),
    ]
    .into_iter()
    {
        body = body.child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    Radio::new(format!("mouse-led-mode-{mode}"))
                        .label(title)
                        .checked(led_mode == Some(mode))
                        .disabled(led_mode.is_none())
                        .on_click(cx.listener(move |this, _: &bool, window, cx| {
                            this.apply("/indicatorLedStatus", json!(mode), window, cx);
                        })),
                )
                .child(
                    div()
                        .pl_6()
                        .text_color(rgb(theme::TEXT_MUTED))
                        .child(description),
                ),
        );
    }
    if led_mode.is_some_and(|mode| !(1..=3).contains(&mode)) {
        body = body.child(div().text_color(rgb(theme::TEXT_MUTED)).child(format!(
            "当前文件包含未识别的指示灯模式 {}，请选择一个模式进行替换。",
            led_mode.unwrap()
        )));
    }
    let receiver = div()
        .relative()
        .flex_none()
        .w(px(105.))
        .h(px(250.))
        .overflow_hidden()
        .child(
            img(source)
                .absolute()
                .left(px(-570.))
                .top(px(-690.))
                .w(px(855.))
                .h(px(998.)),
        )
        // 底图灯位圆心为 (52.5, 230.5)，25px 遮罩完整覆盖黄色光晕并对齐绿色灯点。
        .child(
            div()
                .absolute()
                .left(px(40.))
                .top(px(218.))
                .size(px(25.))
                .bg(rgb(0x111111))
                .child(
                    canvas(
                        |_, _, _| (),
                        |bounds, _, window, _| {
                            let scale = window.scale_factor();
                            let center = bounds.center();
                            // 只对齐一次圆心，路径绘制保留半径，避免两层背景分别取整产生偏移。
                            let center = point(
                                px((f32::from(center.x) * scale).round() / scale),
                                px((f32::from(center.y) * scale).round() / scale),
                            );
                            for (radius, color) in [(7., 0x278d17), (3.5, 0x60e83c)] {
                                let point_at =
                                    |x: f32, y: f32| center + point(px(x * radius), px(y * radius));
                                let control = 0.552_284_8;
                                let mut circle = PathBuilder::fill();
                                circle.move_to(point_at(1., 0.));
                                circle.cubic_bezier_to(
                                    point_at(0., 1.),
                                    point_at(1., control),
                                    point_at(control, 1.),
                                );
                                circle.cubic_bezier_to(
                                    point_at(-1., 0.),
                                    point_at(-control, 1.),
                                    point_at(-1., control),
                                );
                                circle.cubic_bezier_to(
                                    point_at(0., -1.),
                                    point_at(-1., -control),
                                    point_at(-control, -1.),
                                );
                                circle.cubic_bezier_to(
                                    point_at(1., 0.),
                                    point_at(control, -1.),
                                    point_at(1., -control),
                                );
                                circle.close();
                                if let Ok(path) = circle.build() {
                                    window.paint_path(path, rgb(color));
                                }
                            }
                        },
                    )
                    .size_full(),
                ),
        );
    let led_body = div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_5()
        .min_w_0()
        .child(div().flex_1().min_w(px(220.)).child(body))
        .child(receiver);
    let led = theme::driver_panel(
        "LED 指示灯",
        None,
        None,
        None,
        led_body.into_any_element(),
        window,
        cx,
    );
    let mut page = div()
        .flex()
        .flex_col()
        .gap_4()
        .w_full()
        .min_w_0()
        .child(visual)
        .child(led);
    let mut mapping_rows = Vec::new();
    for key in ["mappings", "sidePanelMappings", "macro"] {
        if let Some(value) = profile.get(key) {
            mapping_rows.push(generic_fields::render_generic_row(
                editor,
                key,
                value,
                &format!("/{key}"),
                window,
                cx,
            ));
        }
    }
    page = page.when(!mapping_rows.is_empty(), |page| {
        page.child(theme::driver_panel(
            "按键映射",
            None,
            None,
            Some("点击产品两侧标签可查看当前层映射列表。此处提供侧键与宏的数据编辑入口。".into()),
            div()
                .flex()
                .flex_col()
                .children(mapping_rows)
                .into_any_element(),
            window,
            cx,
        ))
    });
    page.into_any_element()
}
