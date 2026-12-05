use astral_core::render::covered::covered;
use serde_json::{Value, json};

fn view(id: &str, label: &str, depth: u64) -> Value {
    json!({
        "id": id,
        "label": label,
        "frame": { "x": 380.0, "y": 40.0, "width": 32.0, "height": 32.0 },
        "depth": depth,
    })
}

fn selectors(raw: &Value) -> Vec<Value> {
    covered(raw)
        .as_array()
        .expect("a list")
        .iter()
        .map(|entry| entry["selector"].clone())
        .collect()
}

#[test]
fn keeps_only_the_innermost_identified_view() {
    let raw = json!([view("header-row", "", 3), view("guild-events", "", 5)]);
    assert_eq!(selectors(&raw), vec![json!({ "id": "guild-events" })]);
}

#[test]
fn keeps_identified_siblings() {
    let raw = json!([view("guild-invite", "", 5), view("guild-events", "", 5)]);
    assert_eq!(
        selectors(&raw),
        vec![json!({ "id": "guild-invite" }), json!({ "id": "guild-events" })]
    );
}

#[test]
fn an_id_wins_over_a_label() {
    let raw = json!([view("dm-new-message", "New Message", 4)]);
    assert_eq!(selectors(&raw), vec![json!({ "id": "dm-new-message" })]);
}

#[test]
fn a_label_counts_only_without_an_id() {
    assert_eq!(selectors(&json!([view("", "Stickers", 6)])), vec![json!({ "label": "Stickers" })]);
    assert_eq!(selectors(&json!([view("x", "Stickers", 6)])), Vec::<Value>::new());
}

#[test]
fn drops_ids_outside_three_to_ninety_five_bytes() {
    let longest = "a".repeat(95);
    let too_long = "b".repeat(96);
    let raw = json!([view(&too_long, "", 2), view(&longest, "", 2), view("ab", "", 2)]);
    assert_eq!(selectors(&raw), vec![json!({ "id": longest })]);
}

#[test]
fn drops_labels_over_eighty_eight_bytes() {
    let longest = "c".repeat(88);
    let too_long = "d".repeat(89);
    let raw = json!([view("", &too_long, 2), view("", &longest, 2)]);
    assert_eq!(selectors(&raw), vec![json!({ "label": longest })]);
}

#[test]
fn astral_nodes_neither_report_nor_hide_their_row() {
    let raw = json!([
        view("guild-row", "", 3),
        view("astral.tap.1", "", 4),
        view("settings.row.astral", "", 4),
        view("astral.back", "", 4),
    ]);
    assert_eq!(selectors(&raw), vec![json!({ "id": "guild-row" })]);
}

#[test]
fn reports_one_entry_per_selector() {
    let raw = json!([
        view("screen-a", "", 1),
        view("guild-events", "", 5),
        view("screen-b", "", 1),
        view("guild-events", "", 5),
    ]);
    assert_eq!(selectors(&raw), vec![json!({ "id": "guild-events" })]);
}

#[test]
fn keeps_the_frame() {
    let raw = json!([{
        "id": "guild-events",
        "label": "",
        "frame": { "x": 362.5, "y": 40.0, "width": 32.0, "height": 30.0 },
        "depth": 5,
    }]);
    assert_eq!(
        covered(&raw),
        json!([{
            "selector": { "id": "guild-events" },
            "frame": { "x": 362.5, "y": 40.0, "width": 32.0, "height": 30.0 },
        }])
    );
}

#[test]
fn skips_entries_without_a_frame_or_depth() {
    let raw = json!([
        { "id": "no-frame", "label": "", "depth": 2 },
        { "id": "no-depth", "label": "", "frame": { "x": 1.0, "y": 2.0, "width": 3.0, "height": 4.0 } },
        { "id": "text-frame", "label": "", "frame": { "x": "1", "y": 2.0, "width": 3.0, "height": 4.0 }, "depth": 2 },
        view("guild-events", "", 2),
    ]);
    assert_eq!(selectors(&raw), vec![json!({ "id": "guild-events" })]);
}

#[test]
fn rejects_input_that_is_not_a_list() {
    assert_eq!(covered(&json!({})), Value::Null);
    assert_eq!(covered(&Value::Null), Value::Null);
    assert_eq!(covered(&json!([])), json!([]));
}
