use gpui::{
    AnyElement, App, Context, Div, ElementId, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, SharedString, Stateful, Styled as _, Window, div,
    prelude::FluentBuilder as _, px, rgb, rgba,
};
use gpui_component::{
    Sizable as _, WindowExt as _,
    button::{Button, ButtonVariants as _},
    dialog::DialogButtonProps,
    theme::{Theme, ThemeMode, ThemeTokens},
};

use crate::editor::Editor;

pub const BG_CHROME: u32 = 0x161616;
pub const BG_CANVAS: u32 = 0x222222;
pub const BG_PANEL: u32 = 0x111111;
pub const BG_PANEL_HEADER: u32 = 0x111111;
pub const BG_CONTROL: u32 = 0x202020;
pub const BG_HOVER: u32 = 0x303030;
pub const BG_ACTIVE: u32 = 0x383838;

pub const BORDER_SUBTLE: u32 = 0x303030;
pub const BORDER_STRONG: u32 = 0x555555;

pub const RAZER_GREEN: u32 = 0x44d62c;
pub const RAZER_GREEN_HOVER: u32 = 0x55e23d;
pub const RAZER_GREEN_DARK: u32 = 0x0a1408;
pub const RAZER_GREEN_TINT: u32 = 0x152515;

pub const CURVE_AMBER: u32 = 0xf59e0b;
pub const INFO_BLUE: u32 = 0x60a5fa;
pub const ERROR_RED: u32 = 0xef4444;

pub const TEXT_PRIMARY: u32 = 0xdddddd;
pub const TEXT_SECONDARY: u32 = 0xaaaaaa;
pub const TEXT_MUTED: u32 = 0x808080;

pub fn hsla_hex(hex: u32) -> Hsla {
    rgb(hex).into()
}

/// 覆写 `gpui-component` 全局主题为 Obsidian Hardware 暗黑硬件风格。
pub fn apply_obsidian_hardware_theme(cx: &mut App) {
    Theme::change(ThemeMode::Dark, None, cx);
    let theme = Theme::global_mut(cx);

    theme.font_size = px(13.);
    theme.mono_font_family = "Cascadia Mono".into();
    theme.mono_font_size = px(12.);
    theme.radius = px(5.);
    theme.radius_lg = px(7.);
    theme.shadow = false;
    theme.sheet.margin_top = px(42.);

    let c = &mut theme.colors;
    c.background = hsla_hex(BG_CANVAS);
    c.foreground = hsla_hex(TEXT_PRIMARY);
    c.border = hsla_hex(BORDER_SUBTLE);
    c.input = hsla_hex(BORDER_STRONG);
    c.ring = hsla_hex(RAZER_GREEN);

    c.title_bar = hsla_hex(BG_CHROME);
    c.title_bar_border = hsla_hex(BORDER_SUBTLE);
    c.status_bar = hsla_hex(BG_CHROME);
    c.status_bar_border = hsla_hex(BORDER_SUBTLE);

    c.popover = hsla_hex(BG_PANEL);
    c.popover_foreground = hsla_hex(TEXT_PRIMARY);
    c.overlay = rgba(0x00000099).into();

    c.primary = hsla_hex(RAZER_GREEN);
    c.primary_hover = hsla_hex(RAZER_GREEN_HOVER);
    c.primary_active = hsla_hex(RAZER_GREEN);
    c.primary_foreground = hsla_hex(RAZER_GREEN_DARK);

    c.button = hsla_hex(BG_CONTROL);
    c.button_hover = hsla_hex(BG_HOVER);
    c.button_active = hsla_hex(BG_ACTIVE);
    c.button_foreground = hsla_hex(TEXT_PRIMARY);

    c.button_primary = hsla_hex(RAZER_GREEN);
    c.button_primary_hover = hsla_hex(RAZER_GREEN_HOVER);
    c.button_primary_active = hsla_hex(RAZER_GREEN);
    c.button_primary_foreground = hsla_hex(RAZER_GREEN_DARK);

    c.secondary = hsla_hex(BG_PANEL_HEADER);
    c.secondary_hover = hsla_hex(BG_HOVER);
    c.secondary_active = hsla_hex(BG_ACTIVE);
    c.secondary_foreground = hsla_hex(TEXT_PRIMARY);

    c.button_secondary = hsla_hex(BG_PANEL_HEADER);
    c.button_secondary_hover = hsla_hex(BG_HOVER);
    c.button_secondary_active = hsla_hex(BG_ACTIVE);
    c.button_secondary_foreground = hsla_hex(TEXT_PRIMARY);

    c.muted = hsla_hex(BG_CONTROL);
    c.muted_foreground = hsla_hex(TEXT_SECONDARY);
    c.accent = hsla_hex(BG_HOVER);
    c.accent_foreground = hsla_hex(TEXT_PRIMARY);

    c.switch = hsla_hex(0x555555);
    c.switch_thumb = hsla_hex(TEXT_PRIMARY);
    c.slider_bar = hsla_hex(RAZER_GREEN);
    c.slider_thumb = hsla_hex(TEXT_PRIMARY);

    c.success = hsla_hex(RAZER_GREEN);
    c.success_foreground = hsla_hex(RAZER_GREEN_DARK);
    c.warning = hsla_hex(CURVE_AMBER);
    c.warning_foreground = hsla_hex(BG_CHROME);
    c.danger = hsla_hex(ERROR_RED);
    c.danger_hover = hsla_hex(0xf87171);
    c.danger_active = hsla_hex(0xdc2626);
    c.danger_foreground = hsla_hex(TEXT_PRIMARY);
    c.button_danger = hsla_hex(ERROR_RED);
    c.button_danger_hover = hsla_hex(0xf87171);
    c.button_danger_active = hsla_hex(0xdc2626);
    c.button_danger_foreground = hsla_hex(TEXT_PRIMARY);
    c.info = hsla_hex(INFO_BLUE);
    c.info_foreground = hsla_hex(BG_CHROME);

    c.list = hsla_hex(BG_PANEL);
    c.list_hover = hsla_hex(BG_HOVER);
    c.list_active = hsla_hex(RAZER_GREEN_TINT);
    c.list_active_border = hsla_hex(RAZER_GREEN);

    c.scrollbar = rgba(0x16161600).into();
    c.scrollbar_thumb = hsla_hex(0x444444);
    c.scrollbar_thumb_hover = hsla_hex(0x666666);

    c.caret = hsla_hex(RAZER_GREEN);
    c.selection = rgba(0x44d62c38).into();

    theme.tokens = ThemeTokens::from(&theme.colors);
}

/// 雷云 4 驱动级沉降面板：绿字标题 + 同行内联控件（开关等）+ 可选右插槽 + 内容区。
pub fn driver_panel(
    title: impl Into<SharedString>,
    inline_after_title: Option<AnyElement>,
    right_slot: Option<AnyElement>,
    description: Option<SharedString>,
    body: AnyElement,
    _window: &mut Window,
    cx: &mut Context<Editor>,
) -> Div {
    let title: SharedString = title.into();
    let help_title = title.clone();
    let title_text = title.to_string();
    let default_description = match title_text.as_str() {
        "DPI 与灵敏度档位" => "查看并调整当前 X/Y 灵敏度、多档位切换和档位可见状态。",
        "轮询率与传感器校准" => "设置有线或无线轮询率、游戏内切换频率和传感器旋转校正。",
        "动态灵敏度" => "切换鼠标速度响应曲线，或在自定义模式下编辑控制点并查看采样表。",
        "游戏模式" => "设置游戏模式状态，以及游戏期间要屏蔽的快捷键和组合键。",
        "游戏手柄输入自定义" => "控制键盘输入直通和已映射游戏手柄按键的输入覆盖。",
        "触发" => "从键盘图例选择键位，分别查看对应的触发行程与 Rapid Trigger 参数。",
        "连续快速触发" | "CONTINUOUS RAPID TRIGGER" => {
            "统一控制所有已配置快速触发参数的键位。"
        }
        "亮度" | "灯光与指示灯" | "灯光与熄灯" => {
            "查看配置中实际保存的背光亮度、快速效果、颜色和自动关闭条件。"
        }
        "无线电源管理" => "查看低电量阈值和设备进入无线休眠前的等待时长。",
        "配置元数据与保留字段" => "查看配置名称、标识符和未由专属面板处理的扩展参数。",
        "设备全部参数" => "按原始配置结构查看并编辑当前设备的参数。",
        _ => "此面板仅展示当前配置文件中实际存在的参数。",
    };
    let help_description = description
        .clone()
        .unwrap_or_else(|| default_description.into());
    let help_button = Button::new(format!("panel-help-{title}"))
        .label("?")
        .xsmall()
        .ghost()
        .tooltip(help_description.clone())
        .on_click(cx.listener(move |_, _, window, cx| {
            open_help_dialog(help_title.clone(), help_description.clone(), window, cx);
        }));

    div()
        .flex()
        .flex_col()
        .flex_none()
        .min_w_0()
        .w_full()
        .rounded(px(5.))
        .bg(rgb(BG_PANEL))
        .child(
            div()
                .flex()
                .flex_none()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_3()
                .px_6()
                .pt_5()
                .pb_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .text_size(px(16.))
                                .font_weight(FontWeight::NORMAL)
                                .text_color(rgb(RAZER_GREEN))
                                .child(title),
                        )
                        .when_some(inline_after_title, |row, el| row.child(el)),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .when_some(right_slot, |row, el| row.child(el))
                        .child(help_button),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .flex_none()
                .min_w_0()
                .gap_3()
                .px_6()
                .pb_6()
                .text_size(px(13.))
                .when_some(description, |col, text| {
                    col.child(
                        div()
                            .text_color(rgb(TEXT_SECONDARY))
                            .line_height(px(20.))
                            .child(text),
                    )
                })
                .child(body),
        )
}

pub fn open_help_dialog(
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    window: &mut Window,
    cx: &mut Context<Editor>,
) {
    let title = title.into();
    let description = description.into();
    window.open_alert_dialog(cx, move |alert, _, _| {
        alert
            .title(title.clone())
            .description(description.clone())
            .button_props(DialogButtonProps::default().ok_text("关闭"))
            .overlay_closable(true)
    });
}

/// 单行细线检查器行（彻底取代散装白底圆角卡片）。
pub fn inspector_row(
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    raw_key: Option<SharedString>,
    highlighted: bool,
    control: AnyElement,
) -> Div {
    inspector_row_with_marker(title, subtitle, raw_key, highlighted, control, None)
}

pub fn inspector_row_with_marker(
    title: impl Into<SharedString>,
    _subtitle: impl Into<SharedString>,
    _raw_key: Option<SharedString>,
    highlighted: bool,
    control: AnyElement,
    marker: Option<AnyElement>,
) -> Div {
    div()
        .flex()
        .flex_none()
        .flex_wrap()
        .w_full()
        .min_w_0()
        .items_center()
        .justify_between()
        .gap_2()
        .py_2()
        .rounded(px(4.))
        .when(highlighted, |row| row.bg(rgb(RAZER_GREEN_TINT)))
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .min_w(px(120.))
                .flex_1()
                .child(div().text_size(px(13.)).child(title.into()))
                .when_some(marker, |row, badge| row.child(badge)),
        )
        .child(div().flex_none().child(control))
}

/// 单行等宽轮询率方格按钮（雷云 4 驱动样式：激活为 1px 雷蛇绿描边 + 暗绿底）。
pub fn polling_box(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    active: bool,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .h(px(30.))
        .px_2()
        .rounded(px(4.))
        .border_1()
        .border_color(rgb(if active { RAZER_GREEN } else { BORDER_STRONG }))
        .bg(rgb(if active { RAZER_GREEN_TINT } else { BG_CONTROL }))
        .font_family("Cascadia Mono")
        .text_size(px(11.5))
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        })
        .text_color(rgb(if active { RAZER_GREEN } else { TEXT_SECONDARY }))
        .cursor_pointer()
        .hover(|s| {
            s.bg(rgb(if active { RAZER_GREEN_TINT } else { BG_HOVER }))
                .text_color(rgb(TEXT_PRIMARY))
        })
        .child(label.into())
}

/// 实心雷蛇绿胶囊分段按钮项（用于 `[ 标准 | Hypershift ]`、`[ 响应式 | 中等 | 稳定 ]`、曲线模式）。
pub fn pill_item(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    active: bool,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .h(px(26.))
        .px_3()
        .rounded_full()
        .bg(rgb(if active { RAZER_GREEN } else { BG_CONTROL }))
        .text_size(px(11.5))
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        })
        .text_color(rgb(if active {
            RAZER_GREEN_DARK
        } else {
            TEXT_SECONDARY
        }))
        .cursor_pointer()
        .hover(|s| {
            if active {
                s.bg(rgb(RAZER_GREEN_HOVER))
            } else {
                s.bg(rgb(BG_HOVER)).text_color(rgb(TEXT_PRIMARY))
            }
        })
        .child(label.into())
}

/// 胶囊外槽容器。
pub fn pill_track() -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(2.))
        .p(px(2.))
        .rounded_full()
        .border_1()
        .border_color(rgb(BORDER_STRONG))
        .bg(rgb(BG_CONTROL))
}

/// 键帽徽标（用于 Snap Tap / 双键敲击优先 / 游戏模式快捷键）。
pub fn keycap_badge(text: impl Into<SharedString>, active: bool) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .min_w(px(30.))
        .h(px(26.))
        .px_2()
        .rounded(px(4.))
        .border_1()
        .border_b_2()
        .border_color(rgb(if active { RAZER_GREEN } else { BORDER_STRONG }))
        .bg(rgb(if active { RAZER_GREEN_TINT } else { BG_CONTROL }))
        .font_family("Cascadia Mono")
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(if active { RAZER_GREEN } else { TEXT_PRIMARY }))
        .child(text.into())
}

pub fn format_hsla_hex(color: Hsla) -> String {
    let rgba = color.to_rgb();
    let r = (rgba.r.clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (rgba.g.clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (rgba.b.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub fn parse_hex_color(raw: &str) -> Option<Hsla> {
    let trimmed = raw.trim();
    let hex = trimmed.strip_prefix('#').unwrap_or(trimmed);
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let val = u32::from_str_radix(hex, 16).ok()?;
    Some(hsla_hex(val))
}

/// 驱动设置区采用两列卡片，窄窗口按列顺序排列。
pub fn settings_columns(left: Vec<AnyElement>, right: Vec<AnyElement>, window: &Window) -> Div {
    let wide = window.viewport_size().width >= px(1000.);
    div()
        .flex()
        .items_start()
        .gap_4()
        .w_full()
        .min_w_0()
        .when(!wide, |row| row.flex_col())
        .children(
            [left, right]
                .into_iter()
                .filter(|cards| wide || !cards.is_empty())
                .map(|cards| {
                    div()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .min_w_0()
                        .w_full()
                        .when(wide, |column| column.flex_1())
                        .children(cards)
                }),
        )
}

pub fn windows_properties_panel(
    title: &str,
    links: &[(&str, &str)],
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let body = div()
        .flex()
        .flex_col()
        .items_start()
        .gap_3()
        .children(links.iter().map(|&(label, argument)| {
            let argument = argument.to_owned();
            Button::new(format!("windows-properties-{argument}"))
                .label(label.to_owned())
                .ghost()
                .small()
                .on_click(cx.listener(move |this, _, window, cx| {
                    let mut command = std::process::Command::new("control.exe");
                    command.arg(&argument);
                    #[cfg(windows)]
                    {
                        use std::os::windows::process::CommandExt as _;
                        command.creation_flags(0x08000000);
                    }
                    if let Err(error) = command.spawn() {
                        this.notify(
                            gpui_component::notification::NotificationType::Error,
                            format!("打开 Windows 属性失败：{error}"),
                            window,
                            cx,
                        );
                    }
                }))
        }));
    driver_panel(
        title.to_owned(),
        None,
        None,
        Some("打开系统属性以调整连接设备的 Windows 设置。".into()),
        body.into_any_element(),
        window,
        cx,
    )
    .into_any_element()
}
