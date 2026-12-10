use crate::{editor::Editor, theme};
use gpui::{
    AnyElement, Context, IntoElement, ParentElement as _, Styled as _, Window, div, px, relative,
    rgb,
};
use gpui_component::{Disableable as _, checkbox::Checkbox};

pub fn render(window: &mut Window, cx: &mut Context<Editor>) -> AnyElement {
    let body =
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                Checkbox::new("asymmetric-cutoff")
                    .label("启用非对称中止")
                    .disabled(true),
            )
            .child("追踪距离")
            .child(
                div()
                    .relative()
                    .h(px(20.))
                    .w_full()
                    .flex()
                    .items_center()
                    .opacity(0.4)
                    .child(
                        div()
                            .h(px(5.))
                            .w_full()
                            .rounded_full()
                            .bg(rgb(theme::RAZER_GREEN)),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(relative(0.5))
                            .size(px(16.))
                            .rounded_full()
                            .bg(rgb(theme::RAZER_GREEN)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child("低")
                    .child("中等")
                    .child("高"),
            )
            .child(div().text_color(rgb(theme::TEXT_SECONDARY)).child(
                "当前导出配置未提供智能追踪的距离与非对称中止参数。请在连接鼠标的驱动中设置。",
            ))
            .child(div().pt_2().child("重置"))
            .child("通过同时按住左键、右键和滚轮 7 秒钟，可以手动重置鼠标。");
    let panel = theme::driver_panel(
        "智能追踪",
        None,
        None,
        Some("无论使用何种表面，都可以根据你的喜好设置单个中止点。".into()),
        body.into_any_element(),
        window,
        cx,
    )
    .into_any_element();
    div()
        .w_full()
        .max_w(px(750.))
        .mx_auto()
        .child(panel)
        .into_any_element()
}
