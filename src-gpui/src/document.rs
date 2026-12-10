use std::{
    path::{Path, PathBuf},
    rc::Rc,
};

use serde_json::Value;
use synapse4_core::{DecodedDocument, DecodedProfile, canonical::compute_profile_hash, codec};

pub struct Document {
    pub path: PathBuf,
    pub current: DecodedDocument,
    pub saved: DecodedDocument,
    pub selected: usize,
    undo: Vec<(usize, Value)>,
    redo: Vec<(usize, Value)>,
    is_dirty: bool,
    cached_profile: Option<(usize, Rc<Value>)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParameterChange {
    pub profile_index: usize,
    pub pointer: String,
    pub before: Option<Value>,
    pub after: Option<Value>,
}

impl Document {
    pub fn open(path: PathBuf) -> Result<Self, String> {
        if !supported(&path) {
            return Err("请选择 .synapse4 或 .json 配置文件".into());
        }
        let content = std::fs::read_to_string(&path)
            .map_err(|error| format!("无法读取 {}：{error}", path.display()))?;
        let current = codec::decode_synapse4_str(content.trim_start_matches('\u{feff}'))
            .map_err(|error| error.to_string())?;
        Ok(Self {
            path,
            saved: current.clone(),
            current,
            selected: 0,
            undo: Vec::new(),
            redo: Vec::new(),
            is_dirty: false,
            cached_profile: None,
        })
    }

    pub fn profile(&self) -> Option<&DecodedProfile> {
        self.current.profiles.get(self.selected)
    }

    pub fn dirty(&self) -> bool {
        self.is_dirty
    }

    pub fn parameter_changes(&self) -> Vec<ParameterChange> {
        let mut changes = Vec::new();
        for (profile_index, (current, saved)) in self
            .current
            .profiles
            .iter()
            .zip(&self.saved.profiles)
            .enumerate()
        {
            collect_parameter_changes(
                Some(&saved.data),
                Some(&current.data),
                "",
                profile_index,
                &mut changes,
            );
        }
        changes
    }

    /// 滚动重绘复用只读快照，数据写入和撤销重做后重新生成。
    pub fn profile_snapshot(&mut self) -> Option<Rc<Value>> {
        if let Some((index, data)) = &self.cached_profile
            && *index == self.selected
        {
            return Some(data.clone());
        }
        let data = Rc::new(self.profile()?.data.clone());
        self.cached_profile = Some((self.selected, data.clone()));
        Some(data)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    pub fn replace_profile(&mut self, updated: Value) {
        if self
            .profile()
            .is_some_and(|profile| profile.data != updated)
        {
            let previous = self.set_profile(self.selected, updated);
            self.undo.push((self.selected, previous));
            if self.undo.len() > 100 {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
    }

    pub fn history(&mut self, redo: bool) {
        let next = if redo {
            self.redo.pop()
        } else {
            self.undo.pop()
        };
        if let Some((index, data)) = next {
            let previous = self.set_profile(index, data);
            let target = if redo { &mut self.undo } else { &mut self.redo };
            target.push((index, previous));
            self.selected = index;
        }
    }

    fn set_profile(&mut self, index: usize, data: Value) -> Value {
        let profile = &mut self.current.profiles[index];
        profile.computed_hash = compute_profile_hash(&data);
        profile.hash_valid = profile
            .computed_hash
            .eq_ignore_ascii_case(&profile.original_hash);
        let previous = std::mem::replace(&mut profile.data, data);
        self.cached_profile = None;
        self.is_dirty = self
            .current
            .profiles
            .iter()
            .zip(&self.saved.profiles)
            .any(|(current, saved)| current.data != saved.data);
        previous
    }

    pub fn write(&mut self, path: &Path, update_source: bool) -> Result<(), String> {
        let raw = codec::to_raw_file(&self.current).map_err(|error| error.to_string())?;
        let content = serde_json::to_vec_pretty(&raw).map_err(|error| error.to_string())?;
        // The destination confirmed by the file picker may already contain an older export.
        crate::backup::write_document(path, &content, true)
            .map_err(|error| format!("无法保存 {}：{error}", path.display()))?;
        if update_source {
            for (profile, entry) in self.current.profiles.iter_mut().zip(raw.profiles) {
                profile.name = entry.name;
                profile.original_hash = entry.hash.clone();
                profile.computed_hash = entry.hash;
                profile.hash_valid = true;
            }
            self.saved = self.current.clone();
            self.is_dirty = false;
        }
        Ok(())
    }
}

fn collect_parameter_changes(
    before: Option<&Value>,
    after: Option<&Value>,
    pointer: &str,
    profile_index: usize,
    changes: &mut Vec<ParameterChange>,
) {
    if before == after {
        return;
    }

    match (before, after) {
        (Some(Value::Object(before)), Some(Value::Object(after))) => {
            let keys = before
                .keys()
                .chain(after.keys())
                .collect::<std::collections::BTreeSet<_>>();
            for key in keys {
                let child_pointer = format!("{pointer}/{}", escape_pointer_segment(key));
                collect_parameter_changes(
                    before.get(key),
                    after.get(key),
                    &child_pointer,
                    profile_index,
                    changes,
                );
            }
        }
        (Some(Value::Array(before)), Some(Value::Array(after)))
            if pointer == "/mappings" || pointer.starts_with("/mappings/") =>
        {
            for index in 0..before.len().max(after.len()) {
                let child_pointer = format!("{pointer}/{index}");
                collect_parameter_changes(
                    before.get(index),
                    after.get(index),
                    &child_pointer,
                    profile_index,
                    changes,
                );
            }
        }
        _ => changes.push(ParameterChange {
            profile_index,
            pointer: pointer.to_owned(),
            before: before.cloned(),
            after: after.cloned(),
        }),
    }
}

fn escape_pointer_segment(segment: &str) -> String {
    segment.replace('~', "~0").replace('/', "~1")
}

pub fn supported(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            ["synapse4", "json"]
                .iter()
                .any(|kind| kind.eq_ignore_ascii_case(extension))
        })
}

pub fn profile_name(profile: &DecodedProfile) -> &str {
    profile
        .data
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or(&profile.name)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{ParameterChange, collect_parameter_changes};

    #[test]
    fn parameter_changes_keep_leaf_paths_and_summarize_large_arrays() {
        let before = json!({
            "dpi": { "x": 800, "y": 800 },
            "dynamicSensitivity": { "points": [{ "x": 0, "y": 1 }] },
            "a/b": { "~key": "old" },
            "mappings": [{ "inputID": "KEY_A", "rapidTrigger": { "sensitivity": 20 } }]
        });
        let after = json!({
            "dpi": { "x": 1000, "y": 800 },
            "dynamicSensitivity": { "points": [{ "x": 0, "y": 2 }] },
            "a/b": { "~key": "new" },
            "mappings": [{ "inputID": "KEY_A", "rapidTrigger": { "sensitivity": 25 } }]
        });
        let mut changes = Vec::<ParameterChange>::new();

        collect_parameter_changes(Some(&before), Some(&after), "", 0, &mut changes);

        let pointers = changes
            .iter()
            .map(|change| change.pointer.as_str())
            .collect::<Vec<_>>();
        assert!(pointers.contains(&"/dpi/x"));
        assert!(pointers.contains(&"/dynamicSensitivity/points"));
        assert!(pointers.contains(&"/a~1b/~0key"));
        assert!(pointers.contains(&"/mappings/0/rapidTrigger/sensitivity"));
        assert_eq!(changes.len(), 4);
        assert!(changes.iter().all(|change| change.profile_index == 0));
    }
}
