use serde_json::{Map, Value, json};

use crate::app::pressable::{Pressable, pressable};

const MIN_ID_BYTES: usize = 3;
const MAX_ID_BYTES: usize = 95;
const MAX_LABEL_BYTES: usize = 88;
const FRAME_FIELDS: [&str; 4] = ["x", "y", "width", "height"];

pub fn covered(walk: &Value, reach: f64) -> Value {
    let (Some(regions), Some(views)) = (walk["regions"].as_array(), walk["views"].as_array()) else {
        return Value::Null;
    };
    let regions: Vec<Value> = regions.iter().filter_map(frame).collect();
    let mut nearest: Vec<Option<usize>> = vec![None; views.len()];
    let mut found: Vec<(Value, bool)> = Vec::new();
    for (index, view) in views.iter().enumerate() {
        let Some(parent) = view["parent"].as_i64() else {
            continue;
        };
        let above = usize::try_from(parent)
            .ok()
            .filter(|parent| *parent < index)
            .and_then(|parent| nearest[parent]);
        nearest[index] = above;
        let (Some(frame), Some(selector)) = (frame(&view["frame"]), selector(view)) else {
            continue;
        };
        let control = view["pressable"].as_bool() == Some(true) && view["scrolled"].as_bool() != Some(true);
        if !control || !regions.iter().any(|region| covers(region, &frame, reach)) {
            continue;
        }
        if let Some(slot) = above {
            found[slot].1 = true;
        }
        nearest[index] = Some(found.len());
        let scrolls = view["scrolls"].as_bool() == Some(true);
        found.push((json!({ "selector": selector, "frame": frame, "scrolls": scrolls }), false));
    }
    let mut entries: Vec<Value> = Vec::new();
    for (entry, hidden) in found {
        if hidden {
            continue;
        }
        match entries.iter_mut().find(|known| known["selector"] == entry["selector"]) {
            Some(known) => *known = entry,
            None => entries.push(entry),
        }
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

fn covers(region: &Value, view: &Value, reach: f64) -> bool {
    let edges = |frame: &Value| {
        let field = |name: &str| frame[name].as_f64().unwrap_or_default();
        (field("x"), field("y"), field("x") + field("width"), field("y") + field("height"))
    };
    let (left, top, right, bottom) = edges(region);
    let (view_left, view_top, view_right, view_bottom) = edges(view);
    let intersects = view_left < right + reach && left - reach < view_right && view_top < bottom + reach && top - reach < view_bottom;
    let spans = view_left <= left && view_right >= right;
    intersects && !spans
}

fn frame(value: &Value) -> Option<Value> {
    let mut frame = Map::new();
    for field in FRAME_FIELDS {
        let number = value.get(field).filter(|number| number.is_number())?;
        frame.insert(field.to_owned(), number.clone());
    }
    Some(Value::Object(frame))
}
