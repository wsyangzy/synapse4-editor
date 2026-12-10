use std::{cell::Cell, collections::HashMap, path::PathBuf, rc::Rc, time::Duration};

use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, ExternalPaths, FocusHandle, Focusable,
    InteractiveElement as _, IntoElement, KeyBinding, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement as _, PathPromptOptions, Pixels, Point, Render, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, actions, div,
    prelude::FluentBuilder as _, px, rgb,
};
use gpui_component::{
    Sizable as _,
    color_picker::{ColorPickerEvent, ColorPickerState},
    input::{Input, InputEvent, InputState},
    notification::NotificationType,
    scroll::ScrollableElement as _,
    slider::{SliderEvent, SliderState, SliderValue},
};
use serde_json::{Value, json};
use synapse4_core::{CurvePoint, spline};

use crate::{
    chart::{self, CURVE_PATH, MODE_CUSTOM, Plot},
    device::{self, DeckSection, DeviceKind, SectionId},
    document::{self, Document},
    panels::{
        calibration, chrome, drawers, empty, generic_fields, keyboard_competitive,
        keyboard_magnetic, keyboard_visual, lighting_power, mouse_curve, mouse_custom,
        mouse_sensor,
    },
    schema, theme,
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
        KeyBinding::new("escape", Cancel, Some("Editor")),
        KeyBinding::new("delete", RemovePoint, Some("Editor && !Input")),
        KeyBinding::new("tab", NextFocus, Some("Editor")),
        KeyBinding::new("shift-tab", PreviousFocus, Some("Editor")),
    ]);
}

#[derive(Clone)]
pub enum ReplaceAction {
    Open(PathBuf),
    CloseDocument,
}

pub(crate) struct Drag {
    pub index: usize,
    pub cursor: Point<Pixels>,
    pub original: CurvePoint,
    pub preview: Vec<CurvePoint>,
    pub plot: Plot,
}

pub(crate) struct InlineEdit {
    pub path: String,
    pub input: Entity<InputState>,
    pub _sub: Subscription,
}

#[derive(Clone, PartialEq, Eq)]
enum KeyCaptureTarget {
    Replace(String),
    Append(String),
    SnapTapPair(Option<String>),
}

struct KeyCapture {
    target: KeyCaptureTarget,
    special_keys: [bool; 7],
    held_key: Option<String>,
    finished: bool,
    _subscription: Subscription,
}

struct NumericSlider {
    state: Entity<SliderState>,
    _sub: Subscription,
    actuation: bool,
}

struct RapidSlider {
    state: Entity<SliderState>,
    _sub: Subscription,
}

fn rapid_trigger_slider_position(sensitivity_mm: f64) -> f32 {
    (1.1 - sensitivity_mm) as f32
}

fn rapid_trigger_sensitivity(position: f32) -> f64 {
    1.1 - f64::from(position)
}

pub struct Editor {
    pub(crate) document: Option<Document>,
    pub(crate) startup_error: Option<String>,
    focus: FocusHandle,
    pub(crate) scroll: ScrollHandle,
    pub(crate) active_section: SectionId,
    pub(crate) highlight_path: Option<String>,
    pub(crate) curve_expanded: bool,
    pub(crate) dpi_independent: Option<bool>,
    pub(crate) kb_hypershift: bool,
    pub(crate) kb_selected_keys: Vec<String>,
    pub(crate) kb_gamepad_expanded: bool,
    pub(crate) lighting_advanced: bool,
    pub(crate) selected_point: Option<usize>,
    pub(crate) hover_point: Option<usize>,
    pub(crate) plot: Rc<Cell<Option<Plot>>>,
    pub(crate) drag: Option<Drag>,
    pub(crate) inline_edit: Option<InlineEdit>,
    key_capture: Option<KeyCapture>,
    pub(crate) color_picker: Option<Entity<ColorPickerState>>,
    _color_sub: Option<Subscription>,
    rt_sliders: HashMap<String, RapidSlider>,
    numeric_sliders: HashMap<String, NumericSlider>,
    busy: bool,
    busy_message: Option<&'static str>,
}

impl Editor {
    pub fn new(path: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut editor = Self {
            document: None,
            startup_error: None,
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            active_section: SectionId::MetadataAndExtra,
            highlight_path: None,
            curve_expanded: false,
            dpi_independent: None,
            kb_hypershift: false,
            kb_selected_keys: Vec::new(),
            kb_gamepad_expanded: false,
            lighting_advanced: false,
            selected_point: None,
            hover_point: None,
            plot: Rc::new(Cell::new(None)),
            drag: None,
            inline_edit: None,
            key_capture: None,
            color_picker: None,
            _color_sub: None,
            rt_sliders: HashMap::new(),
            numeric_sliders: HashMap::new(),
            busy: false,
            busy_message: None,
        };
        if let Some(path) = path {
            match Document::open(path) {
                Ok(doc) => {
                    editor.document = Some(doc);
                    editor.reset_view_state(window, cx);
                }
                Err(error) => editor.startup_error = Some(error),
            }
        }
        editor
    }

    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
    }

    pub(crate) fn profile(&self) -> Option<&Value> {
        self.document.as_ref()?.profile().map(|p| &p.data)
    }

    pub(crate) fn curve(&self) -> Option<&Value> {
        self.profile()?.pointer(CURVE_PATH)
    }

    pub(crate) fn dirty(&self) -> bool {
        self.document.as_ref().is_some_and(Document::dirty)
    }

    pub(crate) fn is_busy(&self) -> bool {
        self.busy
    }

    pub(crate) fn busy_message(&self) -> Option<&'static str> {
        self.busy_message
    }

    pub(crate) fn device_kind(&self) -> DeviceKind {
        match (self.document.as_ref(), self.profile()) {
            (Some(doc), Some(profile)) => {
                device::detect_device_kind(&doc.current.category, profile)
            }
            _ => DeviceKind::Generic,
        }
    }

    pub(crate) fn sections(&self) -> Vec<DeckSection> {
        let Some(profile) = self.profile() else {
            return Vec::new();
        };
        device::build_sections(self.device_kind(), profile)
    }

    pub(crate) fn notify(
        &self,
        kind: NotificationType,
        message: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        drawers::push_toast(kind, message, window, cx);
    }

    fn load(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        match Document::open(path) {
            Ok(doc) => {
                self.document = Some(doc);
                self.startup_error = None;
                self.scroll = ScrollHandle::new();
                self.reset_view_state(window, cx);
                self.notify(NotificationType::Success, "配置已加载", window, cx);
            }
            Err(error) => self.notify(NotificationType::Error, error, window, cx),
        }
        cx.notify();
    }

    fn reset_view_state(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.scroll = ScrollHandle::new();
        self.active_section = SectionId::MetadataAndExtra;
        self.curve_expanded = false;
        self.dpi_independent = None;
        self.drag = None;
        self.plot.set(None);
        self.selected_point = None;
        self.hover_point = None;
        self.highlight_path = None;
        self.inline_edit = None;
        self.key_capture = None;
        self.kb_hypershift = false;
        self.lighting_advanced = false;
        self.kb_gamepad_expanded = false;
        self.rt_sliders.clear();
        self.numeric_sliders.clear();
        self.kb_selected_keys.clear();
        if let Some(first) = self.sections().first() {
            self.active_section = first.id;
        }
        self.sync_widget_states(window, cx);
    }

    /// 同步 `ColorPickerState`（快速灯效主色）与 `SliderState`（键盘单键 Rapid Trigger 灵敏度）。
    pub(crate) fn sync_widget_states(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(hex) = self
            .profile()
            .and_then(|p| p.pointer("/quickEffects/selectedEffectSetting/color1"))
            .and_then(Value::as_str)
        {
            let hsla =
                theme::parse_hex_color(hex).unwrap_or_else(|| theme::hsla_hex(theme::RAZER_GREEN));
            if let Some(picker) = &self.color_picker {
                picker.update(cx, |s, cx| s.set_value(hsla, window, cx));
            } else {
                let picker = cx.new(|cx| ColorPickerState::new(window, cx).default_value(hsla));
                let sub = cx.subscribe_in(&picker, window, |this, _, event, _window, cx| {
                    if let ColorPickerEvent::Change(Some(color)) = event {
                        let next_hex = theme::format_hsla_hex(*color);
                        // 直接写回文档，避免在 ColorPicker 回调内重入更新 picker 实体
                        this.apply_raw(
                            "/quickEffects/selectedEffectSetting/color1",
                            json!(next_hex),
                            cx,
                        );
                    }
                });
                self.color_picker = Some(picker);
                self._color_sub = Some(sub);
            }
        } else {
            self.color_picker = None;
            self._color_sub = None;
        }

        let slider_values = self
            .rt_sliders
            .keys()
            .map(|pointer| {
                let raw = self
                    .profile()
                    .and_then(|profile| {
                        keyboard_visual::parameter_value(profile, pointer, self.kb_hypershift)
                    })
                    .and_then(Value::as_f64)
                    .unwrap_or(4.0);
                let sensitivity = schema::rapid_trigger_to_mm(raw);
                (pointer.clone(), rapid_trigger_slider_position(sensitivity))
            })
            .collect::<Vec<_>>();
        for (pointer, mm) in slider_values {
            if let Some(slider) = self.rt_sliders.get(&pointer) {
                slider.state.update(cx, |state, cx| {
                    state.set_value(SliderValue::Single(mm), window, cx)
                });
            }
        }
        let numeric_values = self
            .numeric_sliders
            .iter()
            .filter_map(|(pointer, slider)| {
                let profile = self.profile()?;
                let position = if slider.actuation {
                    let key = pointer.split('/').nth(2)?;
                    4.1 - schema::raw_actuation_to_mm(keyboard_visual::actuation_raw(
                        profile,
                        key,
                        self.kb_hypershift,
                    ))
                } else {
                    profile.pointer(pointer)?.as_f64()?
                };
                Some((pointer.clone(), position as f32))
            })
            .collect::<Vec<_>>();
        for (pointer, value) in numeric_values {
            if let Some(slider) = self.numeric_sliders.get(&pointer) {
                slider.state.update(cx, |state, cx| {
                    state.set_value(SliderValue::Single(value), window, cx)
                });
            }
        }
    }

    pub(crate) fn numeric_slider(
        &mut self,
        pointer: &str,
        raw: f64,
        range: (f32, f32, f32),
        actuation: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<SliderState> {
        if let Some(slider) = self.numeric_sliders.get(pointer) {
            return slider.state.clone();
        }
        let position = if actuation {
            4.1 - schema::raw_actuation_to_mm(raw)
        } else {
            raw
        } as f32;
        let state = cx.new(|_| {
            SliderState::new()
                .min(range.0)
                .max(range.1)
                .step(range.2)
                .default_value(position)
        });
        let target = pointer.to_owned();
        let subscription =
            cx.subscribe_in(
                &state,
                window,
                move |this, _, event, window, cx| match event {
                    SliderEvent::Change(_) => cx.notify(),
                    SliderEvent::Release(value) => {
                        let value = f64::from(value.start());
                        let next = if actuation {
                            json!(schema::mm_to_raw_actuation(4.1 - value))
                        } else {
                            json!(value.round() as i64)
                        };
                        if actuation {
                            this.apply_keyboard_actuation(next.as_u64().unwrap(), cx);
                        } else {
                            this.apply_keyboard_parameter(&target, next, cx);
                        }
                        this.sync_widget_states(window, cx);
                    }
                },
            );
        self.numeric_sliders.insert(
            pointer.to_owned(),
            NumericSlider {
                state: state.clone(),
                _sub: subscription,
                actuation,
            },
        );
        state
    }

    /// 单次写回所选键位，默认值仅在编辑时生成，已有刻度保持各自差值。
    fn apply_keyboard_actuation(&mut self, raw: u64, cx: &mut Context<Self>) {
        let Some(mut profile) = self.profile().cloned() else {
            return;
        };
        for key in &self.kb_selected_keys {
            let Some((entry, sub)) =
                keyboard_visual::ensure_key_mapping(&mut profile, key, self.kb_hypershift)
            else {
                continue;
            };
            let points = &mut profile["mappings"][entry]["mapping"][sub]["actuationPoint"];
            let previous = points.pointer("/0").and_then(Value::as_u64).unwrap_or(raw);
            if let Some(second) = points.pointer("/1").and_then(Value::as_u64) {
                let shifted = (i128::from(second) + i128::from(raw) - i128::from(previous))
                    .clamp(0, 65520) as u64;
                *points.pointer_mut("/1").unwrap() = json!(shifted);
            }
            *points.pointer_mut("/0").unwrap() = json!(raw);
        }
        self.apply_raw("", profile, cx);
    }

    pub(crate) fn set_keyboard_rapid_trigger(
        &mut self,
        enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.commit_inline_edit(window, cx);
        let Some(mut profile) = self.profile().cloned() else {
            return;
        };
        for key in &self.kb_selected_keys {
            if enabled {
                if let Some((entry, sub)) =
                    keyboard_visual::ensure_key_mapping(&mut profile, key, self.kb_hypershift)
                {
                    let mapping = &mut profile["mappings"][entry]["mapping"][sub];
                    if !mapping.get("rapidTrigger").is_some_and(Value::is_object) {
                        // 新版驱动导出通过 rapidTrigger 对象的存在表示逐键启用。
                        mapping["rapidTrigger"] = json!({"makeSensitivity": 4, "breakSensitivity": 4, "isEnableUpStroke": false});
                    }
                }
            } else if let Some((entry, _)) =
                keyboard_visual::locate_key_mapping(&profile, key, self.kb_hypershift)
                && let Some(mappings) = profile["mappings"][entry]["mapping"].as_array_mut()
            {
                for mapping in mappings {
                    if let Some(mapping) = mapping.as_object_mut() {
                        mapping.remove("rapidTrigger");
                    }
                }
            }
        }
        self.apply_raw("", profile, cx);
        self.rt_sliders.clear();
        self.sync_widget_states(window, cx);
    }

    /// 逐键参数与 UI 指针解耦，避免新增映射或撤销后数组下标发生变化。
    pub(crate) fn apply_keyboard_parameter(
        &mut self,
        pointer: &str,
        value: Value,
        cx: &mut Context<Self>,
    ) {
        let Some((_, field)) = pointer
            .strip_prefix("/keyboard/")
            .and_then(|path| path.split_once("/rapidTrigger/"))
        else {
            self.apply_raw(pointer, value, cx);
            return;
        };
        let Some(mut profile) = self.profile().cloned() else {
            return;
        };
        for key in &self.kb_selected_keys {
            let Some((entry, sub)) =
                keyboard_visual::locate_key_mapping(&profile, key, self.kb_hypershift)
            else {
                continue;
            };
            if let Some(rt) = profile["mappings"][entry]["mapping"][sub]
                .get_mut("rapidTrigger")
                .and_then(Value::as_object_mut)
            {
                rt.insert(field.to_owned(), value.clone());
            }
        }
        self.apply_raw("", profile, cx);
    }

    pub(crate) fn rapid_trigger_slider(
        &mut self,
        pointer: &str,
        raw: f64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<SliderState> {
        let position = rapid_trigger_slider_position(schema::rapid_trigger_to_mm(raw));
        if let Some(slider) = self.rt_sliders.get(pointer) {
            return slider.state.clone();
        }

        let state = cx.new(|_| {
            SliderState::new()
                .min(0.1)
                .max(1.0)
                .step(0.1)
                .default_value(position)
        });
        let target = pointer.to_owned();
        let subscription =
            cx.subscribe_in(
                &state,
                window,
                move |this, _, event, window, cx| match event {
                    SliderEvent::Change(_) => cx.notify(),
                    SliderEvent::Release(value) => {
                        let sensitivity = rapid_trigger_sensitivity(value.start());
                        let raw = schema::mm_to_rapid_trigger(sensitivity);
                        this.apply_keyboard_parameter(&target, json!(raw), cx);
                        this.sync_widget_states(window, cx);
                    }
                },
            );
        self.rt_sliders.insert(
            pointer.to_owned(),
            RapidSlider {
                state: state.clone(),
                _sub: subscription,
            },
        );
        state
    }

    pub(crate) fn toggle_keyboard_key(
        &mut self,
        key_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.commit_inline_edit(window, cx);
        let key_id = keyboard_visual::canonical_key(&key_id).to_owned();
        if let Some(index) = self
            .kb_selected_keys
            .iter()
            .position(|selected| keyboard_visual::canonical_key(selected) == key_id)
        {
            self.kb_selected_keys.remove(index);
        } else {
            self.kb_selected_keys.push(key_id);
        }
        self.sync_widget_states(window, cx);
        cx.notify();
    }

    pub(crate) fn set_keyboard_selection(
        &mut self,
        keys: Vec<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.commit_inline_edit(window, cx);
        self.kb_selected_keys.clear();
        for key in keys {
            let key = keyboard_visual::canonical_key(&key).to_owned();
            if !self.kb_selected_keys.contains(&key) {
                self.kb_selected_keys.push(key);
            }
        }
        self.sync_widget_states(window, cx);
        cx.notify();
    }

    pub(crate) fn set_keyboard_layer(
        &mut self,
        hypershift: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.commit_inline_edit(window, cx);
        self.kb_hypershift = hypershift;
        self.rt_sliders.clear();
        self.numeric_sliders.clear();
        self.sync_widget_states(window, cx);
        cx.notify();
    }

    pub(crate) fn select_profile(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy
            || !self
                .document
                .as_ref()
                .is_some_and(|doc| index < doc.current.profiles.len() && doc.selected != index)
        {
            return;
        }
        self.commit_inline_edit(window, cx);
        let section = self.active_section;
        let hypershift = self.kb_hypershift;
        let selected_keys = self.kb_selected_keys.clone();
        if let Some(doc) = self.document.as_mut()
            && index < doc.current.profiles.len()
            && doc.selected != index
        {
            doc.selected = index;
            self.reset_view_state(window, cx);
            if self.sections().iter().any(|item| item.id == section) {
                self.active_section = section;
            }
            if self.device_kind() == DeviceKind::Keyboard {
                self.kb_hypershift = hypershift;
                self.kb_selected_keys = selected_keys;
            }
            self.focus(window, cx);
            cx.notify();
        }
    }

    pub(crate) fn open_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.busy_message = Some("正在选择配置文件…");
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
                editor.busy_message = None;
                match chosen {
                    Ok(Ok(Some(paths))) => {
                        if let Some(path) = paths.into_iter().next() {
                            editor.request_open(path, window, cx);
                        }
                    }
                    Ok(Ok(None)) => {}
                    Ok(Err(error)) => editor.notify(
                        NotificationType::Error,
                        format!("无法选择文件：{error}"),
                        window,
                        cx,
                    ),
                    Err(error) => editor.notify(
                        NotificationType::Error,
                        format!("文件选择已中断：{error}"),
                        window,
                        cx,
                    ),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn request_open(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        if !document::supported(&path) {
            self.notify(
                NotificationType::Error,
                "请选择 .synapse4 或 .json 配置文件",
                window,
                cx,
            );
        } else if self.dirty() {
            drawers::open_unsaved_dialog(
                cx.entity().downgrade(),
                ReplaceAction::Open(path),
                window,
                cx,
            );
        } else {
            self.load(path, window, cx);
        }
    }

    pub fn should_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.busy {
            return false;
        }
        if self.document.is_some() {
            self.close_document(window, cx);
            false
        } else {
            true
        }
    }

    pub fn close_document(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy || self.document.is_none() {
            return;
        }
        self.commit_inline_edit(window, cx);
        if self.dirty() {
            drawers::open_unsaved_dialog(
                cx.entity().downgrade(),
                ReplaceAction::CloseDocument,
                window,
                cx,
            );
        } else {
            self.clear_document(window, cx);
        }
    }

    fn clear_document(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.document = None;
        self.startup_error = None;
        self.scroll = ScrollHandle::new();
        self.reset_view_state(window, cx);
        self.focus(window, cx);
        cx.notify();
        window.refresh();
    }

    pub(crate) fn execute_replace(
        &mut self,
        replace: ReplaceAction,
        save_first: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if save_first {
            let Some(path) = self.document.as_ref().map(|d| d.path.clone()) else {
                return;
            };
            if let Err(err) = self
                .document
                .as_mut()
                .expect("doc checked")
                .write(&path, true)
            {
                self.notify(NotificationType::Error, err, window, cx);
                return;
            }
        }
        match replace {
            ReplaceAction::Open(path) => self.load(path, window, cx),
            ReplaceAction::CloseDocument => self.clear_document(window, cx),
        }
    }

    pub(crate) fn save(&mut self, export: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(document) = self.document.as_ref() else {
            return;
        };
        if !export {
            self.write(document.path.clone(), true, window, cx);
            return;
        }
        let suggested = document.path.with_extension("synapse4");
        let directory = document
            .path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(std::path::Path::to_path_buf)
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| ".".into());
        let picker =
            cx.prompt_for_new_path(&directory, suggested.file_name().and_then(|n| n.to_str()));
        self.busy = true;
        self.busy_message = Some("正在选择导出位置…");
        cx.spawn_in(window, async move |editor, window| {
            let chosen = picker.await;
            let _ = editor.update_in(window, |editor, window, cx| {
                editor.busy = false;
                editor.busy_message = None;
                match chosen {
                    Ok(Ok(Some(mut path))) => {
                        if !path
                            .extension()
                            .is_some_and(|e| e.eq_ignore_ascii_case("synapse4"))
                        {
                            let mut name = path.into_os_string();
                            name.push(".synapse4");
                            path = name.into();
                        }
                        if let Some(source) = editor.document.as_ref().map(|d| d.path.clone()) {
                            let same = path == source
                                || match (path.canonicalize(), source.canonicalize()) {
                                    (Ok(p), Ok(s)) => p == s,
                                    _ => false,
                                };
                            editor.write(path, same, window, cx);
                        }
                    }
                    Ok(Ok(None)) => {}
                    Ok(Err(err)) => editor.notify(
                        NotificationType::Error,
                        format!("无法选择导出位置：{err}"),
                        window,
                        cx,
                    ),
                    Err(err) => editor.notify(
                        NotificationType::Error,
                        format!("导出选择已中断：{err}"),
                        window,
                        cx,
                    ),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn write(&mut self, path: PathBuf, source: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = self.document.as_mut() else {
            return;
        };
        match document.write(&path, source) {
            Ok(()) => self.notify(
                NotificationType::Success,
                format!(
                    "{} {}（已重算 MD5）",
                    if source { "已保存" } else { "已导出" },
                    path.display()
                ),
                window,
                cx,
            ),
            Err(error) => self.notify(NotificationType::Error, error, window, cx),
        }
        cx.notify();
    }

    fn apply_raw(&mut self, path: &str, value: Value, cx: &mut Context<Self>) -> bool {
        if self.busy {
            return false;
        }
        if let Some(document) = &mut self.document
            && let Some(profile) = document.profile()
        {
            let mut data = profile.data.clone();
            let linked_y = if path == "/dpi/x" {
                let independent = self
                    .dpi_independent
                    .unwrap_or_else(|| data.pointer("/dpi/x") != data.pointer("/dpi/y"));
                (!independent).then_some("/dpi/y".to_owned())
            } else if let Some(stage_path) = path.strip_suffix("/x")
                && stage_path.starts_with("/dpiStages/stages/")
                && let Some(stage) = data.pointer(stage_path)
            {
                let independent = stage
                    .get("independent")
                    .and_then(Value::as_bool)
                    .unwrap_or_else(|| stage.get("x") != stage.get("y"));
                (!independent).then(|| format!("{stage_path}/y"))
            } else {
                None
            };
            if let Some(target) = data.pointer_mut(path) {
                *target = value.clone();
                if let Some(y_path) = linked_y
                    && let Some(y) = data.pointer_mut(&y_path)
                    && y.is_number()
                    && value.is_number()
                {
                    *y = value;
                }
                document.replace_profile(data);
                cx.notify();
                return true;
            }
        }
        false
    }

    pub(crate) fn apply(
        &mut self,
        path: &str,
        value: Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.apply_raw(path, value, cx) {
            self.sync_widget_states(window, cx);
        }
    }

    pub(crate) fn apply_curve(
        &mut self,
        result: Result<Value, String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok(value) => self.apply(CURVE_PATH, value, window, cx),
            Err(error) => self.notify(NotificationType::Error, error, window, cx),
        }
    }

    pub(crate) fn apply_point(
        &mut self,
        index: usize,
        point: CurvePoint,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let curve = self.curve().ok_or("动态灵敏度配置已不存在")?;
        let mut items = chart::items(curve);
        let item = items.get_mut(index).ok_or("控制点已不存在")?;
        item["x"] = json!(point.x);
        item["y"] = json!(point.y);
        let value = chart::recompile(curve, items)?;
        self.apply(CURVE_PATH, value, window, cx);
        Ok(())
    }

    pub(crate) fn add_point(
        &mut self,
        point: CurvePoint,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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
        items.insert(
            index,
            json!({
                "x": spline::round2(x.clamp(min, max)),
                "y": spline::round2(point.y).clamp(0.1, 5.),
            }),
        );
        self.apply_curve(chart::recompile(curve, items), window, cx);
        self.selected_point = Some(index);
    }

    pub(crate) fn remove_point(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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
        self.apply_curve(chart::recompile(curve, items), window, cx);
        self.selected_point = None;
        self.hover_point = None;
    }

    pub(crate) fn history(&mut self, redo: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.key_capture = None;
        if self.busy {
            return;
        }
        if let Some(document) = &mut self.document {
            let before = document.selected;
            document.history(redo);
            self.inline_edit = None;
            self.selected_point = None;
            self.hover_point = None;
            self.drag = None;
            if before != document.selected {
                self.reset_view_state(window, cx);
            } else {
                self.sync_widget_states(window, cx);
            }
            cx.notify();
        }
    }

    fn start_key_capture(
        &mut self,
        target: KeyCaptureTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy {
            return;
        }
        self.commit_inline_edit(window, cx);
        self.focus(window, cx);
        let weak = cx.entity().downgrade();
        // Intercept before shortcut dispatch so recorded keys do not invoke editor actions.
        let subscription = cx.intercept_keystrokes(move |event, window, cx| {
            let _ = weak.update(cx, |this, cx| {
                if this.key_capture.is_none() || !this.focus.is_focused(window) {
                    return;
                }
                cx.stop_propagation();
                if let Some(capture) = &mut this.key_capture {
                    if capture.finished {
                        return;
                    }
                    if capture.held_key.as_deref() == Some(event.keystroke.key.as_str()) {
                        return;
                    }
                    capture.held_key = Some(event.keystroke.key.clone());
                }
                if event.keystroke.key == "escape" {
                    this.cancel_inline_edit(window, cx);
                } else if let Some(key) = keyboard_competitive::recorded_key(&event.keystroke.key) {
                    this.accept_recorded_key(key, window, cx);
                } else {
                    this.notify(
                        NotificationType::Info,
                        "请按键盘上的单个键，Esc 可取消录入",
                        window,
                        cx,
                    );
                }
            });
        });
        self.key_capture = Some(KeyCapture {
            target,
            special_keys: keyboard_competitive::special_key_states(),
            held_key: None,
            finished: false,
            _subscription: subscription,
        });
        cx.notify();
    }

    fn accept_recorded_key(&mut self, key: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(capture) = &self.key_capture else {
            return;
        };
        let target = capture.target.clone();
        let result = match target {
            KeyCaptureTarget::Replace(path) => {
                keyboard_competitive::replace_recorded_key(self.profile(), &path, &key)
            }
            KeyCaptureTarget::Append(path) => {
                keyboard_competitive::append_recorded_key(self.profile(), &path, &key)
            }
            KeyCaptureTarget::SnapTapPair(None) => {
                if keyboard_competitive::snap_tap_contains(self.profile(), &key) {
                    self.notify(
                        NotificationType::Warning,
                        "此键已用于 SNAP TAP 键对，请选择其他键",
                        window,
                        cx,
                    );
                } else if let Some(capture) = &mut self.key_capture {
                    capture.target = KeyCaptureTarget::SnapTapPair(Some(key));
                    cx.notify();
                }
                return;
            }
            KeyCaptureTarget::SnapTapPair(Some(first)) => {
                keyboard_competitive::append_snap_tap_pair(self.profile(), &first, &key)
            }
        };
        match result {
            Ok((path, value)) => {
                // Keep swallowing auto-repeat until release, including shortcut keys.
                if let Some(capture) = &mut self.key_capture
                    && capture.held_key.is_some()
                {
                    capture.finished = true;
                } else {
                    self.key_capture = None;
                }
                self.apply(&path, value, window, cx);
            }
            Err(error) => self.notify(NotificationType::Warning, error, window, cx),
        }
    }

    pub(crate) fn render_key_recorder(
        &self,
        path: &str,
        key: Option<&str>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        use gpui_component::button::Button;
        let target = if key.is_some() {
            KeyCaptureTarget::Replace(path.to_owned())
        } else {
            KeyCaptureTarget::Append(path.to_owned())
        };
        let recording = self
            .key_capture
            .as_ref()
            .is_some_and(|capture| !capture.finished && capture.target == target);
        let label = if recording {
            "请按键…".to_owned()
        } else {
            key.map(schema::clean_key_name)
                .unwrap_or_else(|| "+ 添加按键".into())
        };
        div()
            .flex_none()
            .child(
                Button::new(format!("record-key-{path}"))
                    .label(label)
                    .small()
                    .outline()
                    .when(recording, |button| {
                        button
                            .border_color(rgb(theme::RAZER_GREEN))
                            .text_color(rgb(theme::RAZER_GREEN))
                    })
                    .tooltip(if recording {
                        "按下单个键完成录入，Esc 或点击其他位置取消".to_owned()
                    } else {
                        format!(
                            "点击后按键录入{}",
                            key.map(|key| format!(" · {key}")).unwrap_or_default()
                        )
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.start_key_capture(target.clone(), window, cx);
                    })),
            )
            .into_any_element()
    }

    pub(crate) fn render_snap_tap_add(&self, cx: &mut Context<Self>) -> AnyElement {
        use gpui_component::button::{Button, ButtonVariants as _};
        let label = match self
            .key_capture
            .as_ref()
            .filter(|capture| !capture.finished)
            .map(|capture| &capture.target)
        {
            Some(KeyCaptureTarget::SnapTapPair(None)) => "请按第一个键 · Esc 取消".to_owned(),
            Some(KeyCaptureTarget::SnapTapPair(Some(first))) => {
                format!("已录入 {} · 请按第二个键", schema::clean_key_name(first))
            }
            _ => "+ 新增键对".to_owned(),
        };
        Button::new("st-add")
            .label(label)
            .small()
            .ghost()
            .on_click(cx.listener(|this, _, window, cx| {
                this.start_key_capture(KeyCaptureTarget::SnapTapPair(None), window, cx);
            }))
            .into_any_element()
    }

    /// 内联数值/文本编辑：点击展示值切换为 `gpui-component::Input`，回车或失焦自动校验写回。
    pub(crate) fn start_inline_edit(
        &mut self,
        path: String,
        initial: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.key_capture = None;
        let input = cx.new(|cx| InputState::new(window, cx).default_value(initial));
        input.update(cx, |s, cx| s.focus(window, cx));
        let sub = cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
            InputEvent::PressEnter { .. } | InputEvent::Blur => {
                this.commit_inline_edit(window, cx);
            }
            _ => {}
        });
        self.inline_edit = Some(InlineEdit {
            path,
            input,
            _sub: sub,
        });
        cx.notify();
    }

    pub(crate) fn cancel_inline_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let capturing = self.key_capture.take().is_some();
        if self.inline_edit.take().is_some() || capturing {
            self.focus(window, cx);
            cx.notify();
        }
    }

    pub(crate) fn commit_inline_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(edit) = self.inline_edit.take() else {
            return;
        };
        let raw = edit.input.read(cx).value().to_string();
        let path = edit.path;

        // 修改动态曲线控制点 X/Y 时同步按单调三次样条重算 250 点 LUT
        if let Some(rest) = path.strip_prefix("/dynamicSensitivity/points/") {
            let mut parts = rest.split('/');
            if let (Some(idx_s), Some(axis)) = (parts.next(), parts.next())
                && let Ok(idx) = idx_s.parse::<usize>()
                && let Ok(num) = raw.trim().parse::<f64>()
                && num.is_finite()
                && let Some(curve) = self.curve()
            {
                let pts = chart::points(curve);
                if let Some(&old) = pts.get(idx) {
                    let target = if axis == "x" {
                        CurvePoint { x: num, y: old.y }
                    } else {
                        CurvePoint { x: old.x, y: num }
                    };
                    if let Some(clamped) = chart::moved(&pts, idx, target)
                        && let Err(err) = self.apply_point(idx, clamped, window, cx)
                    {
                        self.notify(NotificationType::Error, err, window, cx);
                    }
                }
            }
            cx.notify();
            return;
        }

        let Some(old) = self.profile().and_then(|p| p.pointer(&path)).cloned() else {
            return;
        };
        let parsed = if old.is_string() {
            Ok(Value::String(raw))
        } else {
            serde_json::from_str::<Value>(raw.trim())
                .map_err(|err| format!("输入无效：{err}"))
                .and_then(|v| {
                    if old.is_number() && !v.is_number() {
                        Err("请输入有效数字".into())
                    } else {
                        Ok(v)
                    }
                })
        };
        match parsed {
            Ok(val) => self.apply(&path, val, window, cx),
            Err(err) => self.notify(NotificationType::Error, err, window, cx),
        }
        cx.notify();
    }

    pub(crate) fn render_inline_or_value(
        &mut self,
        path: &str,
        display: String,
        raw_initial: String,
        width: Pixels,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if let Some(edit) = &self.inline_edit
            && edit.path == path
        {
            return div()
                .flex_shrink_0()
                .w(width)
                .max_w(width)
                .min_w_0()
                .overflow_hidden()
                .child(Input::new(&edit.input).xsmall())
                .into_any_element();
        }
        let target_path = path.to_owned();
        div()
            .id(format!("inline-val-{path}"))
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .w(width)
            .max_w(width)
            .min_w_0()
            .h(px(26.))
            .px_2()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .rounded(px(4.))
            .bg(rgb(theme::BG_CONTROL))
            .border_1()
            .border_color(rgb(theme::BORDER_STRONG))
            .font_family("Cascadia Mono")
            .text_size(px(11.5))
            .text_color(rgb(theme::TEXT_PRIMARY))
            .cursor_pointer()
            .hover(|s| s.border_color(rgb(theme::RAZER_GREEN)))
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.start_inline_edit(target_path.clone(), raw_initial.clone(), window, cx);
            }))
            .child(display)
            .into_any_element()
    }

    /// 切换顶部模块分页，每次从页面顶部开始显示。
    pub(crate) fn select_section(
        &mut self,
        id: SectionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.key_capture = None;
        if self.active_section == id {
            return;
        }
        self.commit_inline_edit(window, cx);
        self.active_section = id;
        self.scroll = ScrollHandle::new();
        self.highlight_path = None;
        self.drag = None;
        self.plot.set(None);
        self.focus(window, cx);
        cx.notify();
    }

    /// 全局搜索切换到字段所属分页，并恢复目标键位、层与折叠区的可见状态。
    pub(crate) fn jump_to_pointer(
        &mut self,
        top_key: &str,
        pointer: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.commit_inline_edit(window, cx);
        let Some(profile) = self.profile() else {
            return;
        };
        let target_sec =
            device::section_for_pointer(self.device_kind(), top_key, &pointer, profile);
        let target_key = pointer
            .strip_prefix("/mappings/")
            .and_then(|rest| rest.split('/').next())
            .and_then(|index| index.parse::<usize>().ok())
            .and_then(|index| profile.get("mappings")?.get(index))
            .and_then(|entry| {
                Some((
                    entry.get("inputID")?.as_str()?.to_owned(),
                    entry
                        .get("isHyperShift")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                ))
            });
        let sections = self.sections();
        if sections.iter().any(|section| section.id == target_sec) {
            self.select_section(target_sec, window, cx);
            self.scroll = ScrollHandle::new();
        }
        if matches!(
            target_sec,
            SectionId::KeyboardTrigger | SectionId::KeyboardCustom
        ) && let Some((key_id, hypershift)) = target_key
        {
            self.kb_hypershift = hypershift;
            self.set_keyboard_selection(vec![key_id], window, cx);
        }
        if matches!(top_key, "isEnableKeyboardKeys" | "isGamepadOverride") {
            self.kb_gamepad_expanded = true;
        }
        if pointer.starts_with("/dynamicSensitivity/points/") {
            self.curve_expanded = true;
        }
        self.highlight_path = Some(pointer.clone());
        let timer = cx.background_executor().clone();
        cx.spawn_in(window, async move |editor, window| {
            timer.timer(Duration::from_millis(1600)).await;
            let _ = editor.update_in(window, |ed, _, cx| {
                if ed.highlight_path.as_deref() == Some(pointer.as_str()) {
                    ed.highlight_path = None;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn chart_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy {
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
            self.add_point(plot.sample(event.position), window, cx);
        }
        cx.notify();
    }

    pub(crate) fn chart_move(
        &mut self,
        event: &MouseMoveEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(drag) = &mut self.drag {
            let offset = event.position - drag.cursor;
            if f32::from(offset.x).abs().max(f32::from(offset.y).abs()) < 3.
                && drag.preview[drag.index] == drag.original
            {
                return;
            }
            let delta = drag.plot.sample(drag.plot.screen(drag.original) + offset);
            if let Some(next) = chart::moved(&drag.preview, drag.index, delta)
                && next != drag.preview[drag.index]
            {
                drag.preview[drag.index] = next;
                self.hover_point = Some(drag.index);
                cx.notify();
            }
        } else if let (Some(plot), Some(curve)) = (self.plot.get(), self.curve()) {
            let hover = plot.hit(&chart::points(curve), event.position);
            if self.hover_point != hover {
                self.hover_point = hover;
                cx.notify();
            }
        }
    }

    pub(crate) fn chart_up(
        &mut self,
        _event: &MouseUpEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        let point = drag.preview[drag.index];
        if point != drag.original {
            if let Err(error) = self.apply_point(drag.index, point, window, cx) {
                self.notify(NotificationType::Error, error, window, cx);
            }
        } else {
            self.curve_expanded = true;
        }
        cx.notify();
    }

    fn render_section_body(
        &mut self,
        section: &DeckSection,
        kind: DeviceKind,
        profile: &Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match section.id {
            SectionId::MouseSensor => mouse_sensor::render(self, profile, window, cx),
            SectionId::MouseCurve => {
                let curve = mouse_curve::render(self, profile, window, cx);
                let rotation = mouse_sensor::render_rotation(self, profile, window, cx);
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(curve)
                    .child(theme::settings_columns(
                        rotation.into_iter().collect(),
                        Vec::new(),
                        window,
                    ))
                    .into_any_element()
            }
            SectionId::MouseBindings => mouse_custom::render(self, profile, window, cx),
            SectionId::KeyboardCustom => {
                let gaming = keyboard_competitive::render_gaming_mode(self, profile, window, cx);
                let performance =
                    keyboard_magnetic::render_polling_and_deadzone(self, profile, window, cx);
                let windows = theme::windows_properties_panel(
                    "WINDOWS 属性",
                    &[
                        ("打开 Windows 键盘属性", "keyboard"),
                        ("打开 Windows 游戏手柄属性", "joy.cpl"),
                    ],
                    window,
                    cx,
                );
                let interrupt =
                    keyboard_competitive::render_interrupt_cards(self, profile, window, cx);
                let gamepad =
                    keyboard_competitive::render_gamepad_custom(self, profile, window, cx);
                let mappings = profile
                    .get("mappings")
                    .filter(|value| schema::has_content(value))
                    .map(|_| {
                        div().flex().justify_end().child(
                            gpui_component::button::Button::new("kb-mappings-edit")
                                .label("按键映射")
                                .small()
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.commit_inline_edit(window, cx);
                                    if let Some(mappings) = this
                                        .profile()
                                        .and_then(|profile| profile.get("mappings"))
                                        .cloned()
                                    {
                                        drawers::open_json_editor_sheet(
                                            this,
                                            "按键映射".into(),
                                            "/mappings".into(),
                                            &mappings,
                                            window,
                                            cx,
                                        );
                                    }
                                })),
                        )
                    });
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .flex_none()
                    .min_w_0()
                    .children(mappings)
                    .child(theme::settings_columns(gaming, performance, window))
                    .child(theme::settings_columns(vec![windows], interrupt, window))
                    .child(gamepad)
                    .into_any_element()
            }
            SectionId::KeyboardTrigger => {
                keyboard_magnetic::render_trigger_section(self, profile, window, cx)
            }
            SectionId::Calibration => calibration::render(window, cx),
            SectionId::LightingPower => lighting_power::render(self, profile, window, cx),
            SectionId::GenericCore => {
                generic_fields::render_generic_core(self, profile, window, cx)
            }
            SectionId::MetadataAndExtra => {
                generic_fields::render_metadata_and_extra(self, kind, profile, window, cx)
            }
        }
    }
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.key_capture.is_some()
            && (!self.focus.is_focused(window) || !window.is_window_active())
        {
            self.key_capture = None;
        }
        let titlebar = chrome::render_titlebar(self, window, cx);
        let status_bar = chrome::render_status_bar(self);

        let workspace: AnyElement =
            if let Some(profile) = self.document.as_mut().and_then(Document::profile_snapshot) {
                let kind = self.device_kind();
                let sections = self.sections();
                let active = sections
                    .iter()
                    .find(|section| section.id == self.active_section)
                    .or_else(|| sections.first());
                if let Some(section) = active {
                    self.active_section = section.id;
                }
                let tabs = chrome::render_module_tabs(self, &sections, cx);
                let page = if let Some(section) = active {
                    let body = self.render_section_body(section, kind, &profile, window, cx);
                    let deck = div()
                        .id(format!("module-page-{}", section.number))
                        .flex_1()
                        .min_h_0()
                        .min_w_0()
                        .overflow_y_scroll()
                        .track_scroll(&self.scroll)
                        .px_6()
                        .py_5()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .w_full()
                                .max_w(px(1280.))
                                .mx_auto()
                                .child(body),
                        );
                    div()
                        .relative()
                        .flex()
                        .flex_1()
                        .min_h_0()
                        .min_w_0()
                        .child(deck)
                        .vertical_scrollbar(&self.scroll)
                        .into_any_element()
                } else {
                    div().flex_1().into_any_element()
                };

                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .bg(rgb(theme::BG_CANVAS))
                    .child(tabs)
                    .child(page)
                    .into_any_element()
            } else {
                empty::render_empty_state(self, cx)
            };

        div()
            .key_context("Editor")
            .track_focus(&self.focus)
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(theme::BG_CANVAS))
            .text_color(rgb(theme::TEXT_PRIMARY))
            .capture_any_mouse_down(cx.listener(|this, _, _, cx| {
                if this.key_capture.take().is_some() {
                    cx.notify();
                }
            }))
            .on_modifiers_changed(cx.listener(|this, _, window, cx| {
                if !this.focus.is_focused(window) {
                    return;
                }
                if let Some(capture) = &mut this.key_capture {
                    let states = keyboard_competitive::special_key_states();
                    let pressed = states
                        .iter()
                        .zip(capture.special_keys)
                        .position(|(now, before)| *now && !before);
                    capture.special_keys = states;
                    if capture.finished {
                        cx.stop_propagation();
                    } else if let Some(index) = pressed {
                        this.accept_recorded_key(
                            keyboard_competitive::SPECIAL_KEYS[index].into(),
                            window,
                            cx,
                        );
                        cx.stop_propagation();
                    }
                }
            }))
            .on_key_up(cx.listener(|this, event: &gpui::KeyUpEvent, _, cx| {
                if let Some(capture) = &mut this.key_capture
                    && capture.held_key.as_deref() == Some(event.keystroke.key.as_str())
                {
                    if capture.finished {
                        this.key_capture = None;
                    } else {
                        capture.held_key = None;
                    }
                    cx.stop_propagation();
                }
            }))
            .on_action(cx.listener(|this, _: &Open, window, cx| this.open_picker(window, cx)))
            .on_action(cx.listener(|this, _: &Save, window, cx| {
                if this.document.is_some() {
                    this.save(false, window, cx);
                } else {
                    this.open_picker(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Export, window, cx| this.save(true, window, cx)))
            .on_action(cx.listener(|this, _: &Undo, window, cx| this.history(false, window, cx)))
            .on_action(cx.listener(|this, _: &Redo, window, cx| this.history(true, window, cx)))
            .on_action(cx.listener(|this, _: &Find, window, cx| {
                if this.profile().is_some() {
                    drawers::open_search_sheet(this, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Cancel, window, cx| {
                this.cancel_inline_edit(window, cx);
            }))
            .on_action(cx.listener(|this, _: &RemovePoint, window, cx| {
                this.remove_point(window, cx);
            }))
            .on_action(cx.listener(|_, _: &NextFocus, window, cx| window.focus_next(cx)))
            .on_action(cx.listener(|_, _: &PreviousFocus, window, cx| window.focus_prev(cx)))
            .on_drop::<ExternalPaths>(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                if let Some(path) = paths.paths().first() {
                    this.request_open(path.clone(), window, cx);
                }
            }))
            .child(titlebar)
            .child(workspace)
            .child(status_bar)
    }
}

impl Focusable for Editor {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
