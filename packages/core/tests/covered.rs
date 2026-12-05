use astral_core::render::covered::covered;
use serde_json::{Value, json};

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

fn selectors(views: &Value) -> Vec<Value> {
    covered(&walk(views))
        .as_array()
        .expect("a list")
        .iter()
        .map(|entry| entry["selector"].clone())
        .collect()
}

#[test]
fn keeps_only_the_innermost_identified_view() {
    let raw = json!([view("header-row", "", -1), view("guild-events", "", 0)]);
    assert_eq!(selectors(&raw), vec![json!({ "id": "guild-events" })]);
}

#[test]
fn keeps_identified_siblings() {
    let raw = json!([view("guild-invite", "", -1), view("guild-events", "", -1)]);
    assert_eq!(
        selectors(&raw),
        vec![json!({ "id": "guild-invite" }), json!({ "id": "guild-events" })]
    );
}

#[test]
fn an_id_wins_over_a_label() {
    let raw = json!([view("dm-new-message", "New Message", -1)]);
    assert_eq!(selectors(&raw), vec![json!({ "id": "dm-new-message" })]);
}

#[test]
fn a_label_counts_only_without_an_id() {
    assert_eq!(selectors(&json!([view("", "Stickers", -1)])), vec![json!({ "label": "Stickers" })]);
    assert_eq!(selectors(&json!([view("x", "Stickers", -1)])), Vec::<Value>::new());
}

#[test]
fn drops_ids_outside_three_to_ninety_five_bytes() {
    let longest = "a".repeat(95);
    let too_long = "b".repeat(96);
    let raw = json!([view(&too_long, "", -1), view(&longest, "", -1), view("ab", "", -1)]);
    assert_eq!(selectors(&raw), vec![json!({ "id": longest })]);
}

#[test]
fn drops_labels_over_eighty_eight_bytes() {
    let longest = "c".repeat(88);
    let too_long = "d".repeat(89);
    let raw = json!([view("", &too_long, -1), view("", &longest, -1)]);
    assert_eq!(selectors(&raw), vec![json!({ "label": longest })]);
}

#[test]
fn astral_nodes_neither_report_nor_hide_their_row() {
    let raw = json!([
        view("guild-row", "", -1),
        view("astral.tap.1", "", 0),
        view("settings.row.astral", "", 0),
        view("astral.back", "", 0),
    ]);
    assert_eq!(selectors(&raw), vec![json!({ "id": "guild-row" })]);
}

#[test]
fn reports_one_entry_per_selector() {
    let raw = json!([
        view("screen-a", "", -1),
        view("guild-events", "", 0),
        view("screen-b", "", -1),
        view("guild-events", "", 2),
    ]);
    assert_eq!(selectors(&raw), vec![json!({ "id": "guild-events" })]);
}

#[test]
fn keeps_the_frame() {
    let raw = json!([{
        "id": "guild-events",
        "label": "",
        "frame": { "x": 362.5, "y": 40.0, "width": 32.0, "height": 30.0 },
        "parent": -1,
        "pressable": true,
        "scrolls": false,
    }]);
    assert_eq!(
        covered(&walk(&raw)),
        json!([{
            "selector": { "id": "guild-events" },
            "frame": { "x": 362.5, "y": 40.0, "width": 32.0, "height": 30.0 },
        }])
    );
}

#[test]
fn skips_entries_without_a_frame_or_parent() {
    let frame = json!({ "x": 380.0, "y": 40.0, "width": 32.0, "height": 32.0 });
    let text_frame = json!({ "x": "380", "y": 40.0, "width": 32.0, "height": 32.0 });
    let raw = json!([
        { "id": "no-frame", "label": "", "parent": -1, "pressable": true },
        { "id": "no-parent", "label": "", "frame": frame, "pressable": true },
        { "id": "text-frame", "label": "", "frame": text_frame, "parent": -1, "pressable": true },
        view("guild-events", "", -1),
    ]);
    assert_eq!(selectors(&raw), vec![json!({ "id": "guild-events" })]);
}

#[test]
fn a_view_spanning_a_region_width_is_not_covered_by_it() {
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
    assert_eq!(selectors(&json!([screen.clone()])), Vec::<Value>::new());
    assert_eq!(selectors(&json!([row])), Vec::<Value>::new());
    assert_eq!(
        selectors(&json!([screen, view("guild-events", "", 0)])),
        vec![json!({ "id": "guild-events" })]
    );
}

#[test]
fn only_pressable_views_count() {
    let plain = with(view("main-tabs-frame-border", "", -1), "pressable", json!(false));
    assert_eq!(selectors(&json!([plain])), Vec::<Value>::new());
}

#[test]
fn a_plain_child_does_not_hide_its_pressable_parent() {
    let segment = with(
        view("xp-tabs-control:segment:2", "", -1),
        "frame",
        json!({ "x": 304.0, "y": 92.0, "width": 150.0, "height": 31.0 }),
    );
    let text = with(view("", "Stickers", 0), "pressable", json!(false));
    assert_eq!(
        selectors(&json!([segment, text])),
        vec![json!({ "id": "xp-tabs-control:segment:2" })]
    );
}

#[test]
fn a_view_from_another_branch_does_not_hide_an_earlier_one() {
    let segment = with(
        view("xp-tabs-control:segment:2", "", -1),
        "frame",
        json!({ "x": 304.0, "y": 92.0, "width": 150.0, "height": 31.0 }),
    );
    let search = with(
        view("expression.search", "", -1),
        "frame",
        json!({ "x": 9.0, "y": 136.0, "width": 384.0, "height": 38.0 }),
    );
    assert_eq!(
        selectors(&json!([segment, search])),
        vec![json!({ "id": "xp-tabs-control:segment:2" }), json!({ "id": "expression.search" })]
    );
}

#[test]
fn views_in_scrolling_content_are_not_covered() {
    let message = with(view("", "YCG", -1), "scrolls", json!(true));
    assert_eq!(selectors(&json!([message])), Vec::<Value>::new());
}

#[test]
fn rejects_input_that_is_not_a_walk() {
    assert_eq!(covered(&json!([])), Value::Null);
    assert_eq!(covered(&Value::Null), Value::Null);
    assert_eq!(covered(&json!({ "regions": [], "views": {} })), Value::Null);
    assert_eq!(covered(&walk(&json!([]))), json!([]));
}
