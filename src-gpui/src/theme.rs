use gpui::{Div, Stateful, div, prelude::*, px, rgb};

pub const BG: u32 = 0xf6f6f6;
pub const TITLEBAR: u32 = 0xe9e9e9;
pub const SIDEBAR: u32 = 0xeeeeee;
pub const SURFACE: u32 = 0xffffff;
pub const RAISED: u32 = 0xe4e4e4;
pub const LINE: u32 = 0xd5d5d5;
pub const GREEN: u32 = 0x326c2a;
pub const TEXT: u32 = 0x202020;
pub const MUTED: u32 = 0x626262;
pub const ERROR: u32 = 0xb3261e;
pub const SELECTED: u32 = 0xdce9db;
pub const CURVE: u32 = 0x257de0;

pub fn button(
    id: impl Into<gpui::ElementId>,
    text: impl Into<gpui::SharedString>,
    active: bool,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .h(px(34.))
        .px_3()
        .rounded(px(6.))
        .border_1()
        .border_color(rgb(if active { 0xa7c5a4 } else { LINE }))
        .bg(rgb(if active { SELECTED } else { SURFACE }))
        .text_size(px(13.))
        .text_color(rgb(if active { GREEN } else { TEXT }))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(RAISED)).border_color(rgb(0xbababa)))
        .active(|style| style.bg(rgb(0xd4d4d4)))
        .child(text.into())
}

pub fn toggle(id: impl Into<gpui::ElementId>, enabled: bool) -> Stateful<Div> {
    let mut control = div()
        .id(id)
        .h(px(24.))
        .w(px(43.))
        .flex()
        .items_center()
        .px(px(3.))
        .rounded_full()
        .cursor_pointer()
        .bg(rgb(if enabled { GREEN } else { 0x888888 }))
        .hover(|style| style.opacity(0.85));
    if enabled {
        control = control.justify_end();
    } else {
        control = control.justify_start();
    }
    control.child(div().size(px(18.)).rounded_full().bg(rgb(SURFACE)))
}
