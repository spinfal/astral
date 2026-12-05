use serde_json::{Map, Value, json};

use crate::app::pressable::{Pressable, pressable};

const MIN_ID_BYTES: usize = 3;
const MAX_ID_BYTES: usize = 95;
const MAX_LABEL_BYTES: usize = 88;
const FRAME_FIELDS: [&str; 4] = ["x", "y", "width", "height"];

/// Turns the views a platform walk found under the system's regions, listed depth first, into the
/// entries `astral.ui.covered` returns: the innermost views a patch can select, each with its frame.
pub fn covered(raw: &Value) -> Value {
    let Some(views) = raw.as_array() else {
        return Value::Null;
    };
    let mut open: Vec<(u64, usize)> = Vec::new();
    let mut found: Vec<(Value, Value, bool)> = Vec::new();
    for view in views {
        let (Some(depth), Some(frame), Some(selector)) = (view["depth"].as_u64(), frame(&view["frame"]), selector(view)) else {
            continue;
        };
        while open.last().is_some_and(|(above, _)| *above >= depth) {
            open.pop();
        }
        if let Some(&(_, parent)) = open.last() {
            found[parent].2 = true;
        }
        open.push((depth, found.len()));
        found.push((selector, frame, false));
    }
    let mut seen: Vec<Value> = Vec::new();
    let mut entries = Vec::new();
    for (selector, frame, hidden) in found {
        if hidden || seen.contains(&selector) {
            continue;
        }
        seen.push(selector.clone());
        entries.push(json!({ "selector": selector, "frame": frame }));
    }
    Value::Array(entries)
}

fn selector(view: &Value) -> Option<Value> {
    let id = view["id"].as_str().unwrap_or_default();
    if !id.is_empty() {
        let usable = (MIN_ID_BYTES..=MAX_ID_BYTES).contains(&id.len()) && pressable(id) == Pressable::Ignored;
        return usable.then(|| json!({ "id": id }));
    }
    let label = view["label"].as_str().unwrap_or_default();
    (!label.is_empty() && label.len() <= MAX_LABEL_BYTES).then(|| json!({ "label": label }))
}

fn frame(value: &Value) -> Option<Value> {
    let mut frame = Map::new();
    for field in FRAME_FIELDS {
        let number = value.get(field).filter(|number| number.is_number())?;
        frame.insert(field.to_owned(), number.clone());
    }
    Some(Value::Object(frame))
}
