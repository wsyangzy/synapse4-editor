use gpui::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px, rgb};
use gpui_component::{
    Disableable as _, IconName,
    button::{Button, ButtonVariants as _},
};

use crate::{editor::Editor, theme};

pub fn render_empty_state(editor: &Editor, cx: &mut Context<Editor>) -> AnyElement {
    div()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .p_6()
        .bg(rgb(theme::BG_CANVAS))
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap_3()
                .w(px(440.))
                .child(
                    div()
                        .text_size(px(16.))
                        .text_color(rgb(theme::TEXT_PRIMARY))
                        .child("打开一个配置文件"),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(theme::TEXT_SECONDARY))
                        .child("选择 .synapse4 或 .json 文件，也可以拖放到窗口。"),
                )
                .child(
                    Button::new("empty-open-btn")
                        .primary()
                        .icon(IconName::FolderOpen)
                        .label("打开配置文件 · Ctrl+O")
                        .disabled(editor.is_busy())
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_picker(window, cx);
                        })),
                ),
        )
        .into_any_element()
}
