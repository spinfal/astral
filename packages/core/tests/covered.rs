use astral_core::render::covered::covered as covered_within;
use serde_json::{Value, json};

fn covered(walk: &Value) -> Value {
    covered_within(walk, 0.0)
}

fn view(id: &str, label: &str, parent: i64) -> Value {
    json!({
        "id": id,
        "label": label,
        "frame": { "x": 380.0, "y": 40.0, "width": 32.0, "height": 32.0 },
        "parent": parent,
        "pressable": true,
        "scrolls": false,
    })
}

fn with(mut view: Value, field: &str, value: Value) -> Value {
    view[field] = value;
    view
}

fn walk(views: &Value) -> Value {
    json!({ "regions": [{ "x": 382.0, "y": 0.0, "width": 84.0, "height": 174.0 }], "views": views })
}

fn reached(views: &Value, reach: f64) -> Vec<Value> {
    covered_within(&walk(views), reach)
        .as_array()
        .expect("a list")
        .iter()
        .map(|entry| entry["selector"].clone())
        .collect()
}

fn selectors(views: &Value) -> Vec<Value> {
    reached(views, 0.0)
}

fn ids(ids: &[&str]) -> Vec<Value> {
    ids.iter().map(|id| json!({ "id": id })).collect()
}

#[test]
fn keeps_the_innermost_pressable_view_of_each_branch() {
    assert_eq!(
        selectors(&json!([view("header-row", "", -1), view("guild-events", "", 0)])),
        ids(&["guild-events"])
    );
    assert_eq!(
        selectors(&json!([view("guild-invite", "", -1), view("guild-events", "", -1)])),
        ids(&["guild-invite", "guild-events"])
    );
    let segment = with(
        view("xp-tabs-control:segment:2", "", -1),
        "frame",
        json!({ "x": 304.0, "y": 92.0, "width": 150.0, "height": 31.0 }),
    );
    let text = with(view("", "Stickers", 0), "pressable", json!(false));
    assert_eq!(selectors(&json!([segment.clone(), text])), ids(&["xp-tabs-control:segment:2"]));
    let search = with(
        view("expression.search", "", -1),
        "frame",
        json!({ "x": 9.0, "y": 136.0, "width": 384.0, "height": 38.0 }),
    );
    assert_eq!(
        selectors(&json!([segment, search])),
        ids(&["xp-tabs-control:segment:2", "expression.search"])
    );
    let raw = json!([
        view("guild-row", "", -1),
        view("astral.tap.1", "", 0),
        view("settings.row.astral", "", 0),
        view("astral.back", "", 0),
    ]);
    assert_eq!(selectors(&raw), ids(&["guild-row"]));
}

#[test]
fn names_a_view_by_its_id_or_else_its_label() {
    assert_eq!(
        selectors(&json!([view("dm-new-message", "New Message", -1)])),
        ids(&["dm-new-message"])
    );
    assert_eq!(selectors(&json!([view("", "Stickers", -1)])), vec![json!({ "label": "Stickers" })]);
    assert_eq!(selectors(&json!([view("x", "Stickers", -1)])), Vec::<Value>::new());
    let (longest_id, longest_label) = ("a".repeat(95), "c".repeat(88));
    let raw = json!([
        view(&"b".repeat(96), "", -1),
        view(&longest_id, "", -1),
        view("ab", "", -1),
        view("", &"d".repeat(89), -1),
        view("", &longest_label, -1),
    ]);
    assert_eq!(
        selectors(&raw),
        vec![json!({ "id": longest_id }), json!({ "label": longest_label })]
    );
}

#[test]
fn leaves_out_views_that_are_not_controls_under_a_region() {
    let screen = with(
        view("main-tabs", "", -1),
        "frame",
        json!({ "x": 0.0, "y": 0.0, "width": 466.0, "height": 678.0 }),
    );
    let row = with(
        view("xp-backdrop-header", "", -1),
        "frame",
        json!({ "x": 0.0, "y": 16.0, "width": 466.0, "height": 56.0 }),
    );
    let outside = with(
        view("composer", "", -1),
        "frame",
        json!({ "x": 20.0, "y": 600.0, "width": 300.0, "height": 40.0 }),
    );
    let below = with(
        view("guild-settings", "", -1),
        "frame",
        json!({ "x": 400.0, "y": 174.0, "width": 32.0, "height": 32.0 }),
    );
    let plain = with(view("main-tabs-frame-border", "", -1), "pressable", json!(false));
    assert_eq!(selectors(&json!([row, outside, below, plain])), Vec::<Value>::new());
    assert_eq!(selectors(&json!([screen, view("guild-events", "", 0)])), ids(&["guild-events"]));
    let no_regions = json!({ "regions": [], "views": [view("guild-events", "", -1)] });
    assert_eq!(covered(&no_regions), json!([]));
}

#[test]
fn reports_scrolling_controls_only_while_their_list_rests() {
    let scrolling = |view: Value| with(view, "scrolls", json!(true));
    let events = with(
        view("guild-events", "", 2),
        "frame",
        json!({ "x": 420.0, "y": 40.0, "width": 32.0, "height": 32.0 }),
    );
    let passing = with(scrolling(view("settings.row.account", "", -1)), "scrolled", json!(true));
    let raw = json!([
        view("search.entry", "", -1),
        scrolling(view("guild-invite", "", -1)),
        scrolling(view("guild-header", "", -1)),
        scrolling(events),
        passing,
    ]);
    let entries = covered(&walk(&raw));
    let reported: Vec<(Value, Value)> = entries
        .as_array()
        .expect("a list")
        .iter()
        .map(|entry| (entry["selector"].clone(), entry["scrolls"].clone()))
        .collect();
    assert_eq!(
        reported,
        vec![
            (json!({ "id": "search.entry" }), json!(false)),
            (json!({ "id": "guild-invite" }), json!(true)),
            (json!({ "id": "guild-events" }), json!(true)),
        ]
    );
}

#[test]
fn reaches_controls_near_a_region_but_never_rows_that_span_it() {
    let at = |id: &str, parent: i64, frame: Value| with(view(id, "", parent), "frame", frame);
    let raw = json!([
        at("dm.header", -1, json!({ "x": 73.0, "y": 56.0, "width": 377.0, "height": 40.0 })),
        at("dm-new-message", 0, json!({ "x": 300.0, "y": 60.0, "width": 32.0, "height": 32.0 })),
        at("dm-search", 0, json!({ "x": 200.0, "y": 60.0, "width": 32.0, "height": 32.0 })),
        at("guild-search", -1, json!({ "x": 89.0, "y": 190.0, "width": 297.0, "height": 32.0 })),
        at("guild-header", -1, json!({ "x": 0.0, "y": 200.0, "width": 466.0, "height": 48.0 })),
    ]);
    assert_eq!(reached(&raw, 0.0), ids(&["dm.header"]));
    assert_eq!(reached(&raw, 72.0), ids(&["dm-new-message", "guild-search"]));
}

#[test]
fn reports_each_selector_once_with_the_frontmost_frame() {
    let front = json!({ "x": 362.5, "y": 40.0, "width": 32.0, "height": 30.0 });
    let raw = json!([
        view("screen-a", "", -1),
        view("guild-events", "", 0),
        view("screen-b", "", -1),
        with(with(view("guild-events", "", 2), "frame", front.clone()), "scrolls", json!(true)),
    ]);
    assert_eq!(
        covered(&walk(&raw)),
        json!([{ "selector": { "id": "guild-events" }, "frame": front, "scrolls": true }])
    );
}

#[test]
fn skips_malformed_entries_and_input_that_is_not_a_walk() {
    let frame = json!({ "x": 380.0, "y": 40.0, "width": 32.0, "height": 32.0 });
    let text_frame = json!({ "x": "380", "y": 40.0, "width": 32.0, "height": 32.0 });
    let raw = json!([
        { "id": "no-frame", "label": "", "parent": -1, "pressable": true },
        { "id": "no-parent", "label": "", "frame": frame, "pressable": true },
        { "id": "text-frame", "label": "", "frame": text_frame, "parent": -1, "pressable": true },
        view("guild-events", "", -1),
    ]);
    assert_eq!(selectors(&raw), ids(&["guild-events"]));
    assert_eq!(covered(&json!([])), Value::Null);
    assert_eq!(covered(&Value::Null), Value::Null);
    assert_eq!(covered(&json!({ "regions": [], "views": {} })), Value::Null);
    assert_eq!(covered(&walk(&json!([]))), json!([]));
}
