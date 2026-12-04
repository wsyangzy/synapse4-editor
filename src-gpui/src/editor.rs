use std::{cell::Cell, path::PathBuf, rc::Rc};

use gpui::{
    AnyElement, App, Context, ExternalPaths, FocusHandle, Focusable, InteractiveElement,
    KeyBinding, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PathPromptOptions,
    Pixels, ScrollHandle, Window, WindowControlArea, actions, canvas, div, img, prelude::*, px,
    rgb, rgba,
};
use serde_json::{Value, json};
use synapse4_core::{CurvePoint, spline};

use crate::{
    chart::{self, CURVE_PATH, MODE_CUSTOM, Plot},
    document::{self, Document, profile_name},
    field::{self, CURVE, SECTIONS},
    input::TextInput,
    theme,
};

actions!(
    editor,
    [
        Open,
        Save,
        Export,
        Undo,
        Redo,
        Find,
        Accept,
        Cancel,
        RemovePoint,
        NextFocus,
        PreviousFocus
    ]
);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("ctrl-o", Open, Some("Editor")),
        KeyBinding::new("ctrl-s", Save, Some("Editor")),
        KeyBinding::new("ctrl-shift-s", Export, Some("Editor")),
        KeyBinding::new("ctrl-z", Undo, Some("Editor")),
        KeyBinding::new("ctrl-y", Redo, Some("Editor")),
        KeyBinding::new("ctrl-shift-z", Redo, Some("Editor")),
        KeyBinding::new("ctrl-k", Find, Some("Editor")),
        KeyBinding::new("enter", Accept, Some("Editor")),
        KeyBinding::new("escape", Cancel, Some("Editor")),
        KeyBinding::new("delete", RemovePoint, Some("Editor && !TextInput")),
        KeyBinding::new("tab", NextFocus, Some("Editor")),
        KeyBinding::new("shift-tab", PreviousFocus, Some("Editor")),
    ]);
}

enum Replace {
    Open(PathBuf),
    Close,
}

enum Edit {
    Field(String),
    Point(usize),
    Find,
}

enum Overlay {
    Confirm(Replace),
    Edit {
        target: Edit,
        title: String,
        input: gpui::Entity<TextInput>,
        second: Option<gpui::Entity<TextInput>>,
        error: Option<String>,
    },
    Hash,
    Lut,
}

struct Drag {
    index: usize,
    cursor: gpui::Point<Pixels>,
    original: CurvePoint,
    preview: Vec<CurvePoint>,
    plot: Plot,
}

pub struct Editor {
    document: Option<Document>,
    focus: FocusHandle,
    section: usize,
    path: String,
    scroll: ScrollHandle,
    sidebar_scroll: ScrollHandle,
    overlay: Option<Overlay>,
    overlay_focus: FocusHandle,
    message: Option<(String, bool)>,
    busy: bool,
    plot: Rc<Cell<Option<Plot>>>,
    drag: Option<Drag>,
    selected_point: Option<usize>,
    hover: Option<usize>,
}

impl Editor {
    pub fn new(path: Option<PathBuf>, cx: &mut Context<Self>) -> Self {
        let mut editor = Self {
            document: None,
            focus: cx.focus_handle(),
            section: 0,
            path: String::new(),
            scroll: ScrollHandle::new(),
            sidebar_scroll: ScrollHandle::new(),
            overlay: None,
            overlay_focus: cx.focus_handle(),
            message: None,
            busy: false,
            plot: Rc::new(Cell::new(None)),
            drag: None,
            selected_point: None,
            hover: None,
        };
        if let Some(path) = path {
            editor.load(path, cx);
        }
        editor
    }

    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
    }

    fn profile(&self) -> Option<&Value> {
        self.document
            .as_ref()?
            .profile()
            .map(|profile| &profile.data)
    }

    fn curve(&self) -> Option<&Value> {
        self.profile()?.pointer(CURVE_PATH)
    }

    fn dirty(&self) -> bool {
        self.document.as_ref().is_some_and(Document::dirty)
    }

    fn load(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        match Document::open(path) {
            Ok(document) => {
                self.document = Some(document);
                self.sidebar_scroll = ScrollHandle::new();
                self.reset_location();
                self.message = None;
            }
            Err(error) => self.message = Some((error, true)),
        }
        cx.notify();
    }

    fn reset_location(&mut self) {
        let section = self
            .profile()
            .and_then(Value::as_object)
            .and_then(|profile| {
                profile
                    .iter()
                    .map(|(key, value)| field::section(key, value))
                    .min()
            })
            .unwrap_or(6);
        self.navigate(section, String::new());
    }

    fn navigate(&mut self, section: usize, path: String) {
        self.section = section;
        self.path = path;
        self.scroll = ScrollHandle::new();
        self.drag = None;
        self.plot.set(None);
        self.selected_point = None;
        self.hover = None;
    }

    fn report(&mut self, message: impl Into<String>, error: bool, cx: &mut Context<Self>) {
        self.message = Some((message.into(), error));
        cx.notify();
    }

    fn open_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy || self.overlay.is_some() {
            return;
        }
        self.busy = true;
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("打开 Synapse 4 配置".into()),
        });
        cx.spawn_in(window, async move |editor, window| {
            let chosen = picker.await;
            let _ = editor.update_in(window, |editor, window, cx| {
                editor.busy = false;
                match chosen {
                    Ok(Ok(Some(paths))) => {
                        if let Some(path) = paths.into_iter().next() {
                            editor.request_open(path, window, cx);
                        }
                    }
                    Ok(Ok(None)) => {}
                    Ok(Err(error)) => editor.report(format!("无法选择文件：{error}"), true, cx),
                    Err(error) => editor.report(format!("文件选择已中断：{error}"), true, cx),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn request_open(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy || self.overlay.is_some() {
            return;
        }
        if !document::supported(&path) {
            self.report("请选择 .synapse4 或 .json 配置文件", true, cx);
        } else if self.dirty() {
            self.show_overlay(Overlay::Confirm(Replace::Open(path)), window, cx);
        } else {
            self.load(path, cx);
        }
    }

    pub fn should_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.busy {
            return false;
        }
        if self.dirty() {
            self.show_overlay(Overlay::Confirm(Replace::Close), window, cx);
            false
        } else {
            true
        }
    }

    fn save(&mut self, export: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy || self.overlay.is_some() {
            return;
        }
        let Some(document) = self.document.as_ref() else {
            return;
        };
        if !export {
            self.write(document.path.clone(), true, cx);
            return;
        }
        let suggested = document.path.with_extension("synapse4");
        let directory = document
            .path
            .parent()
            .filter(|path| !path.as_os_str().is_empty());
        let directory = directory
            .map(std::path::Path::to_path_buf)
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| ".".into());
        let picker = cx.prompt_for_new_path(
            &directory,
            suggested.file_name().and_then(|name| name.to_str()),
        );
        self.busy = true;
        cx.spawn_in(window, async move |editor, window| {
            let chosen = picker.await;
            let _ = editor.update_in(window, |editor, _, cx| {
                editor.busy = false;
                match chosen {
                    Ok(Ok(Some(mut path))) => {
                        if !path
                            .extension()
                            .is_some_and(|extension| extension.eq_ignore_ascii_case("synapse4"))
                        {
                            let mut name = path.into_os_string();
                            name.push(".synapse4");
                            path = name.into();
                        }
                        let source = &editor.document.as_ref().unwrap().path;
                        let same = path == *source
                            || match (path.canonicalize(), source.canonicalize()) {
                                (Ok(path), Ok(source)) => path == source,
                                _ => false,
                            };
                        editor.write(path, same, cx);
                    }
                    Ok(Ok(None)) => {}
                    Ok(Err(error)) => editor.report(format!("无法选择导出位置：{error}"), true, cx),
                    Err(error) => editor.report(format!("导出选择已中断：{error}"), true, cx),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn write(&mut self, path: PathBuf, source: bool, cx: &mut Context<Self>) {
        let Some(document) = self.document.as_mut() else {
            return;
        };
        match document.write(&path, source) {
            Ok(()) => self.report(
                format!(
                    "{} {}",
                    if source { "已保存" } else { "已导出" },
                    path.display()
                ),
                false,
                cx,
            ),
            Err(error) => self.report(error, true, cx),
        }
    }

    fn apply(&mut self, path: &str, value: Value, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        if let Some(document) = &mut self.document
            && let Some(profile) = document.profile()
        {
            let mut data = profile.data.clone();
            if let Some(target) = data.pointer_mut(path) {
                *target = value;
                document.replace_profile(data);
                self.message = None;
                cx.notify();
            }
        }
    }

    fn apply_curve(&mut self, result: Result<Value, String>, cx: &mut Context<Self>) {
        match result {
            Ok(value) => self.apply(CURVE_PATH, value, cx),
            Err(error) => self.report(error, true, cx),
        }
    }

    fn show_overlay(&mut self, overlay: Overlay, window: &mut Window, cx: &mut Context<Self>) {
        self.drag = None;
        self.overlay = Some(overlay);
        self.overlay_focus.focus(window, cx);
        cx.notify();
    }

    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.overlay = None;
        self.drag = None;
        self.focus(window, cx);
        cx.notify();
    }

    fn edit(
        &mut self,
        target: Edit,
        title: String,
        content: String,
        second: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy {
            return;
        }
        let input = cx.new(|cx| TextInput::new(content, "", cx));
        let second = second.map(|text| cx.new(|cx| TextInput::new(text, "", cx)));
        self.show_overlay(
            Overlay::Edit {
                target,
                title,
                input: input.clone(),
                second,
                error: None,
            },
            window,
            cx,
        );
        input.read(cx).focus_handle(cx).focus(window, cx);
    }

    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.overlay.as_ref() {
            Some(Overlay::Edit { input, second, .. })
                if input.read(cx).composing()
                    || second
                        .as_ref()
                        .is_some_and(|input| input.read(cx).composing()) => {}
            Some(Overlay::Edit { .. }) => {
                if let Err(error) = self.apply_input(window, cx) {
                    if let Some(Overlay::Edit { error: display, .. }) = &mut self.overlay {
                        *display = Some(error);
                        cx.notify();
                    }
                }
            }
            Some(Overlay::Hash | Overlay::Lut) => self.cancel(window, cx),
            _ => {}
        }
    }

    fn apply_input(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<(), String> {
        let Some(Overlay::Edit {
            target,
            input,
            second,
            ..
        }) = &self.overlay
        else {
            return Ok(());
        };
        let text = input.read(cx).text().to_owned();
        match target {
            Edit::Field(path) => {
                let path = path.clone();
                let old = self
                    .profile()
                    .and_then(|data| data.pointer(&path))
                    .ok_or("配置项已不存在")?;
                let value = if old.is_string() {
                    Value::String(text)
                } else {
                    let value: Value = serde_json::from_str(&text)
                        .map_err(|error| format!("JSON 无效：{error}"))?;
                    if old.is_number() && !value.is_number() {
                        return Err("请输入数字".into());
                    }
                    value
                };
                self.apply(&path, value, cx);
            }
            Edit::Point(index) => {
                let index = *index;
                let x = text
                    .trim()
                    .parse::<f64>()
                    .ok()
                    .filter(|x| x.is_finite())
                    .ok_or("速度必须是有限数字")?;
                let y = second
                    .as_ref()
                    .and_then(|input| input.read(cx).text().trim().parse::<f64>().ok())
                    .filter(|y| y.is_finite())
                    .ok_or("倍率必须是有限数字")?;
                let curve = self.curve().ok_or("动态灵敏度配置已不存在")?;
                let points = chart::points(curve);
                let point =
                    chart::moved(&points, index, CurvePoint { x, y }).ok_or("控制点已不存在")?;
                self.apply_point(index, point, cx)?;
            }
            Edit::Find => {
                let query = text.trim().to_lowercase();
                let profile = self.profile().ok_or("请先打开配置文件")?;
                if query.is_empty() {
                    return Err("请输入字段名称".into());
                }
                let found = find_field(profile, "", &query).ok_or("没有匹配的字段")?;
                let (section, path) = found;
                self.navigate(section, path);
            }
        }
        self.cancel(window, cx);
        Ok(())
    }

    fn apply_point(
        &mut self,
        index: usize,
        point: CurvePoint,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let curve = self.curve().ok_or("动态灵敏度配置已不存在")?;
        let mut items = chart::items(curve);
        let item = items.get_mut(index).ok_or("控制点已不存在")?;
        item["x"] = json!(point.x);
        item["y"] = json!(point.y);
        let value = chart::recompile(curve, items)?;
        self.apply(CURVE_PATH, value, cx);
        Ok(())
    }

    fn add_point(&mut self, point: CurvePoint, cx: &mut Context<Self>) {
        let Some(curve) = self.curve() else {
            return;
        };
        let points = chart::points(curve);
        if chart::mode(curve) != MODE_CUSTOM || !(2..8).contains(&points.len()) {
            return;
        }
        let x = spline::round2(point.x).clamp(0.01, 350.);
        let index = points.partition_point(|other| other.x < x).max(1);
        let min = (points[index - 1].x * 100.).floor() / 100. + 0.01;
        let max = points
            .get(index)
            .map_or(350., |p| (p.x * 100.).ceil() / 100. - 0.01);
        if min > max {
            return;
        }
        let mut items = chart::items(curve);
        items.insert(index, json!({ "x": spline::round2(x.clamp(min, max)), "y": spline::round2(point.y).clamp(0.1, 5.) }));
        self.apply_curve(chart::recompile(curve, items), cx);
        self.selected_point = Some(index);
    }

    fn remove_point(&mut self, cx: &mut Context<Self>) {
        if self.section != CURVE || self.overlay.is_some() {
            return;
        }
        let Some(curve) = self.curve() else {
            return;
        };
        let Some(index) = self.selected_point else {
            return;
        };
        let mut items = chart::items(curve);
        if chart::mode(curve) != MODE_CUSTOM
            || index == 0
            || index >= items.len()
            || items.len() <= 2
        {
            return;
        }
        items.remove(index);
        self.apply_curve(chart::recompile(curve, items), cx);
        self.selected_point = None;
        self.hover = None;
    }

    fn chart_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy || self.overlay.is_some() {
            return;
        }
        let (Some(plot), Some(curve)) = (self.plot.get(), self.curve()) else {
            return;
        };
        if chart::mode(curve) != MODE_CUSTOM {
            return;
        }
        let points = chart::points(curve);
        let found = plot.hit(&points, event.position);
        self.focus(window, cx);
        self.selected_point = found;
        if let Some(index) = found {
            self.drag = Some(Drag {
                index,
                cursor: event.position,
                original: points[index],
                preview: points,
                plot,
            });
        } else if event.click_count == 2 && plot.bounds.contains(&event.position) {
            self.add_point(plot.sample(event.position), cx);
        }
        cx.notify();
    }

    fn chart_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.overlay.is_some() {
            return;
        }
        if let Some(drag) = &mut self.drag {
            let offset = event.position - drag.cursor;
            if f32::from(offset.x).abs().max(f32::from(offset.y).abs()) < 3.
                && drag.preview[drag.index] == drag.original
            {
                return;
            }
            let delta = drag.plot.sample(drag.plot.screen(drag.original) + offset);
            if let Some(next) = chart::moved(&drag.preview, drag.index, delta) {
                drag.preview[drag.index] = next;
                self.hover = Some(drag.index);
                cx.notify();
            }
        } else if let (Some(plot), Some(curve)) = (self.plot.get(), self.curve()) {
            let hover = plot.hit(&chart::points(curve), event.position);
            if self.hover != hover {
                self.hover = hover;
                cx.notify();
            }
        }
    }

    fn chart_up(&mut self, event: &MouseUpEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        let point = drag.preview[drag.index];
        if point != drag.original {
            if let Err(error) = self.apply_point(drag.index, point, cx) {
                self.report(error, true, cx);
            }
        } else if drag.plot.hit(&drag.preview, event.position) == Some(drag.index) {
            self.edit(
                Edit::Point(drag.index),
                format!("控制点 {}", drag.index + 1),
                point.x.to_string(),
                Some(point.y.to_string()),
                window,
                cx,
            );
        }
        cx.notify();
    }

    fn history(&mut self, redo: bool, cx: &mut Context<Self>) {
        if self.overlay.is_some() || self.busy {
            return;
        }
        if let Some(document) = &mut self.document {
            let before = document.selected;
            document.history(redo);
            if before != document.selected {
                self.reset_location();
            }
            self.selected_point = None;
            self.hover = None;
            self.drag = None;
            cx.notify();
        }
    }

    fn on_open(&mut self, _: &Open, window: &mut Window, cx: &mut Context<Self>) {
        self.open_picker(window, cx);
    }

    fn on_save(&mut self, _: &Save, window: &mut Window, cx: &mut Context<Self>) {
        if self.document.is_some() {
            self.save(false, window, cx);
        } else {
            self.open_picker(window, cx);
        }
    }

    fn on_export(&mut self, _: &Export, window: &mut Window, cx: &mut Context<Self>) {
        self.save(true, window, cx);
    }

    fn on_undo(&mut self, _: &Undo, _: &mut Window, cx: &mut Context<Self>) {
        self.history(false, cx);
    }

    fn on_redo(&mut self, _: &Redo, _: &mut Window, cx: &mut Context<Self>) {
        self.history(true, cx);
    }

    fn on_find(&mut self, _: &Find, window: &mut Window, cx: &mut Context<Self>) {
        if self.profile().is_some() {
            self.edit(
                Edit::Find,
                "查找配置项".into(),
                String::new(),
                None,
                window,
                cx,
            );
        }
    }

    fn on_accept(&mut self, _: &Accept, window: &mut Window, cx: &mut Context<Self>) {
        self.accept(window, cx);
    }

    fn on_cancel(&mut self, _: &Cancel, window: &mut Window, cx: &mut Context<Self>) {
        if self.overlay.is_some() {
            self.cancel(window, cx);
        }
    }

    fn on_remove_point(&mut self, _: &RemovePoint, _: &mut Window, cx: &mut Context<Self>) {
        self.remove_point(cx);
    }

    fn on_next_focus(&mut self, _: &NextFocus, window: &mut Window, cx: &mut Context<Self>) {
        window.focus_next(cx);
    }

    fn on_previous_focus(
        &mut self,
        _: &PreviousFocus,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus_prev(cx);
    }

    fn confirm_replace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Overlay::Confirm(replace)) = self.overlay.take() else {
            return;
        };
        match replace {
            Replace::Open(path) => self.load(path, cx),
            Replace::Close => window.remove_window(),
        }
    }

    fn save_then_replace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Overlay::Confirm(replace)) = self.overlay.take() else {
            return;
        };
        if let Some(document) = self.document.as_ref() {
            let path = document.path.clone();
            match self
                .document
                .as_mut()
                .expect("document checked above")
                .write(&path, true)
            {
                Ok(()) => match replace {
                    Replace::Open(path) => self.load(path, cx),
                    Replace::Close => window.remove_window(),
                },
                Err(error) => self.report(error, true, cx),
            }
        }
    }

    fn discard_then_replace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.confirm_replace(window, cx);
    }

    fn render_titlebar(&mut self, _cx: &mut Context<Self>) -> AnyElement {
        let dirty = self.dirty();
        let title = div()
            .flex()
            .items_center()
            .gap_1()
            .min_w_0()
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(rgb(theme::TEXT))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child("synapse4-editor"),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(rgb(theme::MUTED))
                    .child("配置编辑器"),
            );
        let left = div()
            .flex()
            .flex_1()
            .items_center()
            .gap(px(9.))
            .min_w_0()
            .h_full()
            .px_3()
            .window_control_area(WindowControlArea::Drag)
            .child(brand_mark())
            .child(title)
            .when(dirty, |titlebar| {
                titlebar.child(
                    div()
                        .ml_2()
                        .rounded(px(5.))
                        .bg(rgb(0xffeed3))
                        .px_2()
                        .py_1()
                        .text_size(px(10.))
                        .text_color(rgb(0x865300))
                        .child("未保存"),
                )
            });
        let controls = div()
            .flex()
            .items_center()
            .h_full()
            .flex_none()
            .child(window_control("minimize", "−", WindowControlArea::Min))
            .child(window_control("maximize", "□", WindowControlArea::Max))
            .child(window_control("close", "×", WindowControlArea::Close));
        div()
            .w_full()
            .min_w_0()
            .justify_between()
            .flex()
            .items_center()
            .h(px(38.))
            .border_b_1()
            .border_color(rgb(theme::LINE))
            .bg(rgb(theme::TITLEBAR))
            .child(left)
            .child(controls)
            .into_any_element()
    }

    fn render_toolbar(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let has_document = self.document.is_some();
        let dirty = self.dirty();
        let file_name = self
            .document
            .as_ref()
            .and_then(|document| document.path.file_name())
            .and_then(|name| name.to_str())
            .unwrap_or("未打开配置")
            .to_owned();
        let left = div()
            .w_full()
            .min_w_0()
            .flex()
            .items_center()
            .gap_2()
            .child(
                theme::button("open-file", "打开配置", false)
                    .on_click(cx.listener(|this, _, window, cx| this.open_picker(window, cx))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().size(px(7.)).rounded_full().bg(rgb(if dirty {
                        0x9a6300
                    } else if has_document {
                        theme::GREEN
                    } else {
                        theme::LINE
                    })))
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .text_size(px(12.))
                            .text_color(rgb(theme::MUTED))
                            .child(file_name),
                    ),
            );
        let actions = div()
            .flex()
            .items_center()
            .gap_2()
            .flex_none()
            .child(
                theme::button("save-file", "保存", has_document && dirty).on_click(cx.listener(
                    |this, _, window, cx| {
                        if this.document.is_some() {
                            this.save(false, window, cx);
                        } else {
                            this.open_picker(window, cx);
                        }
                    },
                )),
            )
            .child(
                theme::button("export-file", "导出", false)
                    .on_click(cx.listener(|this, _, window, cx| this.save(true, window, cx)))
                    .when(!has_document, |button| button.opacity(0.45)),
            )
            .child(div().w(px(1.)).h(px(24.)).mx_1().bg(rgb(theme::LINE)))
            .child(
                theme::button("undo", "撤销", false)
                    .on_click(cx.listener(|this, _, _, cx| this.history(false, cx)))
                    .when(!has_document, |button| button.opacity(0.45)),
            )
            .child(
                theme::button("redo", "重做", false)
                    .on_click(cx.listener(|this, _, _, cx| this.history(true, cx)))
                    .when(!has_document, |button| button.opacity(0.45)),
            )
            .child(theme::button("find", "查找", false).on_click(cx.listener(
                |this, _, window, cx| {
                    if this.profile().is_some() {
                        this.edit(
                            Edit::Find,
                            "查找配置项".into(),
                            String::new(),
                            None,
                            window,
                            cx,
                        );
                    }
                },
            )));
        div()
            .w_full()
            .min_w_0()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .h(px(50.))
            .px_4()
            .border_b_1()
            .border_color(rgb(theme::LINE))
            .bg(rgb(theme::TITLEBAR))
            .child(left)
            .child(actions)
            .into_any_element()
    }

    fn render_sidebar(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let mut sidebar = div()
            .id("sidebar-scroll")
            .flex()
            .flex_col()
            .w(px(220.))
            .h_full()
            .overflow_y_scroll()
            .track_scroll(&self.sidebar_scroll)
            .px_3()
            .py_4()
            .border_r_1()
            .border_color(rgb(theme::LINE))
            .bg(rgb(theme::SIDEBAR));
        if let Some(document) = self.document.as_ref() {
            let selected = document.selected;
            let profiles = document
                .current
                .profiles
                .iter()
                .enumerate()
                .map(|(index, profile)| {
                    let active = selected == index;
                    theme::button(format!("profile-{index}"), profile_name(profile), active)
                        .w_full()
                        .justify_start()
                        .h(px(38.))
                        .px_3()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.busy || this.overlay.is_some() {
                                return;
                            }
                            if let Some(document) = this.document.as_mut() {
                                if index < document.current.profiles.len() {
                                    document.selected = index;
                                    this.reset_location();
                                    cx.notify();
                                }
                            }
                        }))
                })
                .collect::<Vec<_>>();
            sidebar = sidebar
                .child(sidebar_heading("当前设备"))
                .child(
                    div()
                        .px_2()
                        .py_2()
                        .mb_4()
                        .child(div().text_size(px(13.)).text_color(rgb(theme::TEXT)).child(
                            if document.current.device_name.trim().is_empty() {
                                "Synapse 4 设备".to_owned()
                            } else {
                                document.current.device_name.clone()
                            },
                        ))
                        .child(
                            div()
                                .mt_1()
                                .text_size(px(10.))
                                .text_color(rgb(theme::MUTED))
                                .child(document.current.category.to_uppercase()),
                        ),
                )
                .child(sidebar_heading("配置方案"))
                .child(div().flex().flex_col().gap_1().mb_5().children(profiles))
                .child(sidebar_heading("编辑分类"));
            let sections = SECTIONS
                .iter()
                .enumerate()
                .map(|(index, section)| {
                    let active = self.section == index;
                    let count = self
                        .profile()
                        .map(|profile| {
                            field::entries(profile)
                                .into_iter()
                                .filter(|(key, value)| field::section(key, value) == index)
                                .count()
                        })
                        .unwrap_or(0);
                    div()
                        .id(format!("section-{index}"))
                        .flex()
                        .items_center()
                        .gap_2()
                        .w_full()
                        .h(px(34.))
                        .px_3()
                        .rounded(px(7.))
                        .bg(rgb(if active {
                            theme::SELECTED
                        } else {
                            theme::SIDEBAR
                        }))
                        .text_size(px(12.))
                        .text_color(rgb(if active { theme::GREEN } else { theme::MUTED }))
                        .cursor_pointer()
                        .hover(|style| style.bg(rgb(theme::RAISED)))
                        .child(div().size(px(6.)).rounded_full().bg(rgb(if active {
                            theme::GREEN
                        } else {
                            theme::LINE
                        })))
                        .child(div().flex_1().child(*section))
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(theme::MUTED))
                                .child(count.to_string()),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.navigate(index, String::new());
                            cx.notify();
                        }))
                })
                .collect::<Vec<_>>();
            sidebar = sidebar.child(div().flex().flex_col().gap_1().children(sections));

            let file_name = document
                .path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("配置文件")
                .to_owned();
            sidebar = sidebar.child(div().flex_1()).child(
                div()
                    .border_t_1()
                    .border_color(rgb(theme::LINE))
                    .pt_3()
                    .child(sidebar_heading("文件"))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(theme::TEXT))
                            .child(file_name),
                    )
                    .child(
                        div()
                            .mt_1()
                            .text_size(px(10.))
                            .text_color(rgb(theme::MUTED))
                            .child(if document.dirty() {
                                "有未保存的修改"
                            } else {
                                "所有更改均已保存"
                            }),
                    ),
            );
        } else {
            sidebar = sidebar.child(sidebar_heading("快速开始"))
                .child(div().flex().flex_col().gap_2().mt_2()
                    .child(div().text_size(px(12.)).text_color(rgb(theme::MUTED))
                        .child("打开 `.synapse4` 或 `.json` 文件后，配置分类和编辑工具会显示在这里。")))
                .child(div().flex_1())
                .child(theme::button("open-from-sidebar", "选择配置文件", true)
                    .w_full().on_click(cx.listener(|this, _, window, cx| this.open_picker(window, cx))));
        }
        sidebar.into_any_element()
    }

    fn render_workspace(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let is_curve = self.section == CURVE;
        let Some(profile) = self.profile().cloned() else {
            return div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .bg(rgb(theme::BG))
                .child(brand_mark_large())
                .child(
                    div()
                        .mt_5()
                        .text_size(px(21.))
                        .text_color(rgb(theme::TEXT))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child("开始编辑设备配置"),
                )
                .child(
                    div()
                        .mt_2()
                        .text_size(px(13.))
                        .text_color(rgb(theme::MUTED))
                        .child("选择一个 Synapse 4 配置文件，在原生编辑器中调整设备参数。"),
                )
                .child(
                    theme::button("open-empty-state", "打开配置文件", true)
                        .mt_6()
                        .on_click(cx.listener(|this, _, window, cx| this.open_picker(window, cx))),
                )
                .into_any_element();
        };
        let section_title = SECTIONS.get(self.section).copied().unwrap_or("其他配置");
        let section_path = self.path.clone();
        let content = if is_curve {
            self.render_curve(&profile, window, cx)
        } else {
            self.render_section_fields(&profile, cx)
        };
        let mut header = div().flex().items_end().justify_between().mb_5().child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(px(22.))
                        .text_color(rgb(theme::TEXT))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(section_title),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(theme::MUTED))
                        .child(if is_curve {
                            "曲线直接反映输入速度到传感器倍率的映射".to_owned()
                        } else if section_path.is_empty() {
                            "配置字段".to_string()
                        } else {
                            section_path.clone()
                        }),
                ),
        );
        if is_curve {
            header = header.mb_3().flex_none();
        }
        if is_curve && self.curve().is_some() {
            header = header.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        theme::button("curve-hash", "MD5 校验", false).on_click(cx.listener(
                            |this, _, window, cx| this.show_overlay(Overlay::Hash, window, cx),
                        )),
                    )
                    .child(
                        theme::button("curve-lut", "采样表", false).on_click(cx.listener(
                            |this, _, window, cx| this.show_overlay(Overlay::Lut, window, cx),
                        )),
                    ),
            );
        }
        let body = div()
            .id("workspace-scroll")
            .flex_1()
            .min_w_0()
            .min_h_0()
            .px_6()
            .py_5()
            .when(is_curve, |body| {
                body.flex().flex_col().overflow_hidden().py_3()
            })
            .when(!is_curve, |body| {
                body.overflow_y_scroll().track_scroll(&self.scroll)
            })
            .child(header)
            .child(content);
        let status = self.message.as_ref().map(|(message, error)| {
            div()
                .flex()
                .items_center()
                .gap_2()
                .px_6()
                .h(px(31.))
                .border_t_1()
                .border_color(rgb(theme::LINE))
                .bg(rgb(theme::SIDEBAR))
                .text_size(px(11.))
                .text_color(rgb(if *error { theme::ERROR } else { theme::GREEN }))
                .child(if *error { "!" } else { "✓" })
                .child(message.clone())
        });
        let doc_status = self.document.as_ref().map(|document| {
            let profile_count = document.current.profiles.len();
            div()
                .flex()
                .items_center()
                .justify_between()
                .h(px(28.))
                .px_6()
                .bg(rgb(theme::BG))
                .text_size(px(10.))
                .text_color(rgb(theme::MUTED))
                .child(format!("{} 个配置方案", profile_count))
                .child(if self.dirty() {
                    "未保存"
                } else {
                    "已同步"
                })
        });
        let _ = window;
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(rgb(theme::BG))
            .child(body)
            .when_some(status, |element, status| element.child(status))
            .when_some(doc_status, |element, status| element.child(status))
            .into_any_element()
    }

    fn render_section_fields(&mut self, profile: &Value, cx: &mut Context<Self>) -> AnyElement {
        let mut fields = Vec::new();
        for (key, value) in field::entries(profile) {
            if field::section(&key, value) == self.section {
                let path = field::child_path("", &key);
                fields.push(self.render_field(&key, value, &path, 0, cx));
            }
        }
        if fields.is_empty() {
            return div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .min_h(px(220.))
                .text_size(px(12.))
                .text_color(rgb(theme::MUTED))
                .child("此分类下没有配置项")
                .into_any_element();
        }
        div()
            .flex()
            .flex_col()
            .gap_3()
            .children(fields)
            .into_any_element()
    }

    fn render_field(
        &mut self,
        key: &str,
        value: &Value,
        path: &str,
        depth: usize,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        if key == "customSensorAccelerations" {
            let samples = value.as_array().map_or(0, Vec::len);
            return div()
                .flex()
                .items_center()
                .justify_between()
                .px_4()
                .py_3()
                .rounded(px(8.))
                .border_1()
                .border_color(rgb(theme::LINE))
                .bg(rgb(theme::SURFACE))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(theme::TEXT))
                                .child(field::label(key).to_owned()),
                        )
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(theme::MUTED))
                                .child(format!("{samples} 个采样点，由曲线控制点自动生成")),
                        ),
                )
                .child(
                    theme::button("open-lut-table", "查看采样表", false).on_click(cx.listener(
                        |this, _, window, cx| this.show_overlay(Overlay::Lut, window, cx),
                    )),
                );
        }
        match value {
            Value::Bool(enabled) => {
                let enabled = *enabled;
                let target = path.to_owned();
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_4()
                    .py_3()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(rgb(theme::LINE))
                    .bg(rgb(theme::SURFACE))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(theme::TEXT))
                                    .child(field::label(key).to_owned()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(theme::MUTED))
                                    .child(key.to_owned()),
                            ),
                    )
                    .child(theme::toggle(format!("toggle-{path}"), enabled).on_click(
                        cx.listener(move |this, _, _, cx| this.apply(&target, json!(!enabled), cx)),
                    ))
            }
            Value::Object(items) if !items.is_empty() => {
                let children = items
                    .iter()
                    .map(|(child_key, child_value)| {
                        let child_path = field::child_path(path, child_key);
                        self.render_field(child_key, child_value, &child_path, depth + 1, cx)
                    })
                    .collect::<Vec<_>>();
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_1()
                            .pb_1()
                            .child(div().size(px(6.)).rounded_full().bg(rgb(theme::GREEN)))
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .text_color(rgb(theme::TEXT))
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .child(field::label(key).to_owned()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(theme::MUTED))
                                    .child(format!("{} 项", items.len())),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .pl(px(if depth == 0 { 0. } else { 12. }))
                            .children(children),
                    )
            }
            Value::Array(items) if items.is_empty() => div()
                .flex()
                .items_center()
                .justify_between()
                .px_4()
                .py_3()
                .rounded(px(8.))
                .border_1()
                .border_color(rgb(theme::LINE))
                .bg(rgb(theme::SURFACE))
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(theme::TEXT))
                        .child(field::label(key).to_owned()),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(theme::MUTED))
                        .child("空列表"),
                ),
            Value::Array(items) if key == "points" => div()
                .flex()
                .items_center()
                .justify_between()
                .px_4()
                .py_3()
                .rounded(px(8.))
                .border_1()
                .border_color(rgb(theme::LINE))
                .bg(rgb(theme::SURFACE))
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(theme::TEXT))
                        .child(field::label(key).to_owned()),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(theme::MUTED))
                        .child(format!("{} 个控制点", items.len())),
                ),
            Value::Array(items) if items.len() <= 12 => {
                let children = items
                    .iter()
                    .enumerate()
                    .map(|(index, child_value)| {
                        let child_path = field::child_path(path, &index.to_string());
                        self.render_field(
                            &index.to_string(),
                            child_value,
                            &child_path,
                            depth + 1,
                            cx,
                        )
                    })
                    .collect::<Vec<_>>();
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px_1()
                            .pb_1()
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .text_color(rgb(theme::TEXT))
                                    .child(field::label(key).to_owned()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(theme::MUTED))
                                    .child(format!("{} 项", items.len())),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .pl(px(12.))
                            .children(children),
                    )
            }
            Value::Array(items) => div()
                .flex()
                .items_center()
                .justify_between()
                .px_4()
                .py_3()
                .rounded(px(8.))
                .border_1()
                .border_color(rgb(theme::LINE))
                .bg(rgb(theme::SURFACE))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(theme::TEXT))
                                .child(field::label(key).to_owned()),
                        )
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(theme::MUTED))
                                .child("较长列表以摘要形式展示"),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(theme::MUTED))
                        .child(format!("{} 项", items.len())),
                ),
            Value::Object(_) => div()
                .flex()
                .items_center()
                .justify_between()
                .px_4()
                .py_3()
                .rounded(px(8.))
                .border_1()
                .border_color(rgb(theme::LINE))
                .bg(rgb(theme::SURFACE))
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(theme::TEXT))
                        .child(field::label(key).to_owned()),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(theme::MUTED))
                        .child("空对象"),
                ),
            _ => {
                let current = if value.is_string() {
                    value.as_str().unwrap_or_default().to_owned()
                } else {
                    value.to_string()
                };
                let target = path.to_owned();
                let title = field::label(key).to_owned();
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .px_4()
                    .py_3()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(rgb(theme::LINE))
                    .bg(rgb(theme::SURFACE))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(theme::TEXT))
                                    .child(field::label(key).to_owned()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(theme::MUTED))
                                    .child(key.to_owned()),
                            ),
                    )
                    .child(
                        theme::button(format!("edit-{path}"), current.clone(), false)
                            .max_w(px(420.))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.edit(
                                    Edit::Field(target.clone()),
                                    title.clone(),
                                    current.clone(),
                                    None,
                                    window,
                                    cx,
                                );
                            })),
                    )
            }
        }
    }

    fn render_curve(
        &mut self,
        profile: &Value,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(curve) = profile.pointer(CURVE_PATH) else {
            return div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .min_h(px(240.))
                .text_size(px(12.))
                .text_color(rgb(theme::MUTED))
                .child("此配置没有动态灵敏度曲线")
                .into_any_element();
        };
        let points = self
            .drag
            .as_ref()
            .map(|drag| drag.preview.clone())
            .unwrap_or_else(|| chart::points(curve));
        let reference = Vec::new();
        let paint_points = points.clone();
        let (x_max, y_max) = chart::extents(&points, &reference);
        let selected = self.selected_point;
        let hover = self.hover;
        let plot_cell = self.plot.clone();
        let mode = chart::mode(curve);
        let items = chart::items(curve);
        let status = curve.get("state").and_then(Value::as_u64).unwrap_or(0) == 1;
        let hovered = self.hover.and_then(|index| points.get(index).copied());
        let detail = hovered.map_or_else(
            || "悬浮控制点查看坐标，拖动即可调整".to_string(),
            |point| format!("X 速度  {:.2}     Y 倍率  {:.2}×", point.x, point.y),
        );
        let can_edit = mode == MODE_CUSTOM;
        let chart_area = div()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .rounded(px(10.))
            .border_1()
            .border_color(rgb(theme::LINE))
            .bg(rgb(theme::SURFACE))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::chart_down))
            .on_mouse_move(cx.listener(Self::chart_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::chart_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::chart_up))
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
                    .left_3()
                    .top_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .rounded_full()
                            .bg(rgb(theme::RAISED))
                            .px_2()
                            .py_1()
                            .text_size(px(9.))
                            .text_color(rgb(theme::MUTED))
                            .child(if can_edit {
                                "CUSTOM CURVE"
                            } else {
                                "PRESET CURVE"
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(theme::MUTED))
                            .child(format!("{} 个控制点", points.len())),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .bottom_2()
                    .left_3()
                    .right_3()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(theme::MUTED))
                            .child("速度"),
                    )
                    .child(
                        div()
                            .rounded(px(6.))
                            .border_1()
                            .border_color(rgb(theme::LINE))
                            .bg(rgb(theme::BG))
                            .px_2()
                            .py_1()
                            .text_size(px(10.))
                            .text_color(rgb(theme::TEXT))
                            .child(detail),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .left_3()
                    .top(px(48.))
                    .text_size(px(10.))
                    .text_color(rgb(theme::MUTED))
                    .child("倍率"),
            );

        let modes = [(0, "经典"), (1, "自然"), (2, "跳跃"), (3, "自定义")]
            .into_iter()
            .map(|(value, label)| {
                theme::button(format!("curve-mode-{value}"), label, mode == value).on_click(
                    cx.listener(move |this, _, _, cx| {
                        if let Some(mut curve) = this.curve().cloned() {
                            curve["mode"] = json!(value);
                            this.selected_point = None;
                            this.hover = None;
                            this.drag = None;
                            this.apply(CURVE_PATH, curve, cx);
                        }
                    }),
                )
            })
            .collect::<Vec<_>>();
        let mut controls = div()
            .flex()
            .flex_col()
            .items_start()
            .gap_2()
            .mt_4()
            .flex_none()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(theme::toggle("curve-enabled", status).on_click(cx.listener(
                        move |this, _, _, cx| {
                            let enabled = this
                                .curve()
                                .and_then(|curve| curve.get("state"))
                                .and_then(Value::as_u64)
                                .unwrap_or(0)
                                == 1;
                            let mut updated = this.curve().cloned().unwrap_or(Value::Null);
                            updated["state"] = json!(if enabled { 0 } else { 1 });
                            this.apply(CURVE_PATH, updated, cx);
                        },
                    )))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(theme::TEXT))
                                    .child("启用动态灵敏度"),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(theme::MUTED))
                                    .child("拖动曲线上的控制点调整响应"),
                            ),
                    ),
            );
        if can_edit {
            let actions = div()
                .flex()
                .items_center()
                .gap_2()
                .mt_3()
                .child(
                    theme::button("add-curve-point", "＋ 添加控制点", true).on_click(cx.listener(
                        |this, _, _, cx| {
                            let point = this
                                .curve()
                                .map(|curve| chart::points(curve))
                                .and_then(|points| {
                                    points.get(points.len().saturating_sub(2)).copied()
                                })
                                .unwrap_or(CurvePoint { x: 20., y: 1. });
                            this.add_point(
                                CurvePoint {
                                    x: point.x + 10.,
                                    y: point.y,
                                },
                                cx,
                            );
                        },
                    )),
                )
                .child(
                    theme::button("remove-curve-point", "删除选中点", false)
                        .when(self.selected_point.is_none(), |button| button.opacity(0.45))
                        .on_click(cx.listener(|this, _, _, cx| this.remove_point(cx))),
                )
                .child(
                    theme::button("normalize-curve", "规整到 0.01", false).on_click(cx.listener(
                        |this, _, _, cx| {
                            if let Some(curve) = this.curve() {
                                let result = chart::normalize(curve);
                                this.apply_curve(result, cx);
                            }
                        },
                    )),
                );
            controls = controls.child(actions);
        }
        let hashes = self
            .document
            .as_ref()
            .and_then(|document| document.profile())
            .map(|profile| {
                let valid = profile.hash_valid;
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mt_4()
                    .px_4()
                    .py_3()
                    .flex_none()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(rgb(theme::LINE))
                    .bg(rgb(theme::SURFACE))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(div().size(px(7.)).rounded_full().bg(rgb(if valid {
                                theme::GREEN
                            } else {
                                0x9a6300
                            })))
                            .child(div().text_size(px(11.)).text_color(rgb(theme::TEXT)).child(
                                if valid {
                                    "配置签名有效"
                                } else {
                                    "修改后签名待更新"
                                },
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(theme::MUTED))
                            .child(format!("{} 个原始控制点", items.len())),
                    )
            });
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(chart_area)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .mt_3()
                    .flex_none()
                    .children(modes),
            )
            .child(controls)
            .when_some(hashes, |element, hashes| element.child(hashes))
            .when(!can_edit, |element| {
                element.child(
                    div()
                        .mt_3()
                        .rounded(px(8.))
                        .border_1()
                        .border_color(rgb(theme::LINE))
                        .bg(rgb(theme::SURFACE))
                        .px_4()
                        .py_3()
                        .text_size(px(11.))
                        .text_color(rgb(theme::MUTED))
                        .flex_none()
                        .child("当前为预设曲线。选择自定义模式后即可新增、删除和编辑控制点。"),
                )
            })
            .into_any_element()
    }

    fn render_overlay(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let overlay = self.overlay.as_ref()?;
        let body =
            match overlay {
                Overlay::Confirm(replace) => {
                    let action = match replace {
                        Replace::Open(_) => "打开另一个配置文件",
                        Replace::Close => "退出编辑器",
                    };
                    div()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .child(
                            div()
                                .text_size(px(17.))
                                .text_color(rgb(theme::TEXT))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child("保存更改？"),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(theme::MUTED))
                                .child(format!("当前配置有尚未保存的编辑。继续将{action}。")),
                        )
                        .child(
                            div()
                                .flex()
                                .justify_end()
                                .gap_2()
                                .mt_2()
                                .child(theme::button("cancel-replace", "取消", false).on_click(
                                    cx.listener(|this, _, window, cx| this.cancel(window, cx)),
                                ))
                                .child(
                                    theme::button("discard-replace", "放弃更改", false).on_click(
                                        cx.listener(|this, _, window, cx| {
                                            this.discard_then_replace(window, cx)
                                        }),
                                    ),
                                )
                                .child(theme::button("save-replace", "保存并继续", true).on_click(
                                    cx.listener(|this, _, window, cx| {
                                        this.save_then_replace(window, cx)
                                    }),
                                )),
                        )
                }
                Overlay::Edit {
                    title,
                    input,
                    second,
                    error,
                    target,
                } => {
                    let is_find = matches!(target, Edit::Find);
                    let label = match target {
                        Edit::Point(_) => "速度 X",
                        _ => "值",
                    };
                    let mut form = div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .text_size(px(17.))
                                .text_color(rgb(theme::TEXT))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child(title.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(theme::MUTED))
                                .child(label),
                        )
                        .child(input.clone());
                    if let Some(second) = second {
                        form = form
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(theme::MUTED))
                                    .child("倍率 Y"),
                            )
                            .child(second.clone());
                    }
                    if let Some(error) = error {
                        form = form.child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(theme::ERROR))
                                .child(error.clone()),
                        );
                    }
                    form.child(
                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            .mt_2()
                            .child(theme::button("cancel-edit", "取消", false).on_click(
                                cx.listener(|this, _, window, cx| this.cancel(window, cx)),
                            ))
                            .child(
                                theme::button(
                                    "accept-edit",
                                    if is_find { "查找" } else { "应用" },
                                    true,
                                )
                                .on_click(
                                    cx.listener(|this, _, window, cx| this.accept(window, cx)),
                                ),
                            ),
                    )
                }
                Overlay::Hash => {
                    let (valid, original, computed) = self
                        .document
                        .as_ref()
                        .and_then(|document| document.profile())
                        .map(|profile| {
                            (
                                profile.hash_valid,
                                profile.original_hash.clone(),
                                profile.computed_hash.clone(),
                            )
                        })
                        .unwrap_or((false, String::new(), String::new()));
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .text_size(px(17.))
                                .text_color(rgb(theme::TEXT))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child("配置签名"),
                        )
                        .child(hash_row("文件中记录", original))
                        .child(hash_row("当前计算值", computed))
                        .child(
                            div()
                                .rounded(px(7.))
                                .bg(rgb(if valid { theme::SELECTED } else { 0xffeed3 }))
                                .px_3()
                                .py_2()
                                .text_size(px(11.))
                                .text_color(rgb(if valid { theme::GREEN } else { 0x865300 }))
                                .child(if valid {
                                    "当前配置内容与签名一致"
                                } else {
                                    "保存时会依据当前配置内容重新计算签名"
                                }),
                        )
                        .child(div().flex().justify_end().mt_2().child(
                            theme::button("close-hash", "完成", true).on_click(
                                cx.listener(|this, _, window, cx| this.cancel(window, cx)),
                            ),
                        ))
                }
                Overlay::Lut => {
                    let samples = self
                        .curve()
                        .and_then(|curve| curve.get("customSensorAccelerations"))
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    let rows = samples
                        .iter()
                        .enumerate()
                        .map(|(index, value)| {
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .h(px(27.))
                                .px_3()
                                .border_b_1()
                                .border_color(rgb(theme::LINE))
                                .text_size(px(10.))
                                .text_color(rgb(theme::TEXT))
                                .child(format!("{:03}", index + 1))
                                .child(value.as_f64().map_or_else(
                                    || value.to_string(),
                                    |number| format!("{number:.10}"),
                                ))
                        })
                        .collect::<Vec<_>>();
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_size(px(17.))
                                        .text_color(rgb(theme::TEXT))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .child("动态采样表"),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.))
                                        .text_color(rgb(theme::MUTED))
                                        .child(format!("{} 点", samples.len())),
                                ),
                        )
                        .child({
                            let table = div()
                                .id("lut-table-scroll")
                                .flex()
                                .flex_col()
                                .h(px(360.))
                                .overflow_y_scroll()
                                .rounded(px(7.));
                            table
                                .border_1()
                                .border_color(rgb(theme::LINE))
                                .children(rows)
                        })
                        .child(div().flex().justify_end().child(
                            theme::button("close-lut", "关闭", true).on_click(
                                cx.listener(|this, _, window, cx| this.cancel(window, cx)),
                            ),
                        ))
                }
            };
        Some(
            div()
                .absolute()
                .top_0()
                .right_0()
                .bottom_0()
                .left_0()
                .flex()
                .items_center()
                .justify_center()
                .p_6()
                .bg(rgba(0x00000066))
                .occlude()
                .child(
                    div()
                        .w(px(510.))
                        .max_h_full()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .p_5()
                        .rounded(px(12.))
                        .border_1()
                        .border_color(rgb(theme::LINE))
                        .bg(rgb(theme::SURFACE))
                        .shadow_lg()
                        .child(body),
                )
                .into_any_element(),
        )
    }
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let overlay = self.render_overlay(cx);
        div()
            .key_context("Editor")
            .track_focus(&self.focus)
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(theme::BG))
            .text_color(rgb(theme::TEXT))
            .on_action(cx.listener(Self::on_open))
            .on_action(cx.listener(Self::on_save))
            .on_action(cx.listener(Self::on_export))
            .on_action(cx.listener(Self::on_undo))
            .on_action(cx.listener(Self::on_redo))
            .on_action(cx.listener(Self::on_find))
            .on_action(cx.listener(Self::on_accept))
            .on_action(cx.listener(Self::on_cancel))
            .on_action(cx.listener(Self::on_remove_point))
            .on_action(cx.listener(Self::on_next_focus))
            .on_action(cx.listener(Self::on_previous_focus))
            .on_drop::<ExternalPaths>(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                if let Some(path) = paths.paths().first() {
                    this.request_open(path.clone(), window, cx);
                }
            }))
            .child(self.render_titlebar(cx))
            .child(self.render_toolbar(cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.render_sidebar(cx))
                    .child(self.render_workspace(window, cx)),
            )
            .when_some(overlay, |element, overlay| element.child(overlay))
    }
}

fn brand_mark() -> impl IntoElement {
    img("app-icon.ico").size(px(24.))
}

fn brand_mark_large() -> impl IntoElement {
    img("app-icon.ico").size(px(64.))
}

fn window_control(
    id: &'static str,
    glyph: &'static str,
    area: WindowControlArea,
) -> impl IntoElement {
    let control = div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(32.))
        .h_full()
        .text_size(px(15.))
        .text_color(rgb(theme::MUTED))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(theme::RAISED)).text_color(rgb(theme::TEXT)))
        .active(|style| style.bg(rgb(0xd4d4d4)))
        .window_control_area(area)
        .child(glyph);
    control
}

fn sidebar_heading(text: &'static str) -> impl IntoElement {
    div()
        .text_size(px(9.))
        .text_color(rgb(theme::MUTED))
        .mb_2()
        .px_2()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .child(text)
}

fn hash_row(label: &'static str, value: String) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .rounded(px(7.))
        .border_1()
        .border_color(rgb(theme::LINE))
        .bg(rgb(theme::BG))
        .p_3()
        .child(
            div()
                .text_size(px(10.))
                .text_color(rgb(theme::MUTED))
                .child(label),
        )
        .child(
            div()
                .text_size(px(11.))
                .text_color(rgb(theme::TEXT))
                .child(value),
        )
}

fn find_field(profile: &Value, parent: &str, query: &str) -> Option<(usize, String)> {
    fn visit(value: &Value, parent: &str, query: &str) -> Option<String> {
        for (key, value) in field::entries(value) {
            if matches!(key.as_str(), "customSensorAccelerations" | "points") {
                continue;
            }
            let path = field::child_path(parent, &key);
            if key.to_lowercase().contains(query)
                || field::label(&key).to_lowercase().contains(query)
            {
                return Some(path);
            }
            if let Some(hit) = visit(value, &path, query) {
                return Some(hit);
            }
        }
        None
    }
    for (key, value) in field::entries(profile) {
        let section = field::section(&key, value);
        let path = field::child_path(parent, &key);
        if key.to_lowercase().contains(query) || field::label(&key).to_lowercase().contains(query) {
            return Some((section, path));
        }
        if let Some(hit) = visit(value, &path, query) {
            return Some((section, hit));
        }
    }
    None
}
