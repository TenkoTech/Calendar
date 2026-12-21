//! Arrange the calendar and library, set event defaults and choose the first day of new calendars.
use tenko_workspace_sdk::{export_workspace, EditorView, Kind, Part, Slot};

/// Reorder these parts to change the starting layout of new files. Existing
/// documents and canonical storage are independent of this preference.
fn new_document(choice: &str) -> &'static [&'static str] {
    match choice {
        "mon" => &["monday"],
        "sun" => &["sunday"],
        _ => &[],
    }
}

/// Customize what this editor offers. No document values are available here.
fn editor_tools(setting: tenko_workspace_sdk::EditorSetting<'_>) -> Vec<tenko_workspace_sdk::EditorTool> {
    // Draft suggestion in five-minute increments. Existing events never change.
    match setting {
        tenko_workspace_sdk::EditorSetting::EventMinutes(minutes) =>
            vec![tenko_workspace_sdk::EditorTool::EventMinutes(minutes.clamp(5, 240) / 5 * 5)],
        _ => vec![],
    }
}

/// Additional view preferences are independent of the existing editor defaults.
fn editor_plan(setting: tenko_workspace_sdk::EditorSetting<'_>) -> Vec<tenko_workspace_sdk::EditorTool> {
    match setting {
        tenko_workspace_sdk::EditorSetting::StartMinute(m) =>
            vec![tenko_workspace_sdk::EditorTool::StartMinute(m.min(1380))],
        other => editor_tools(other),
    }
}

// Tenko's own Calendar editor and its library, arranged by the `editor-view`
// setting (editors `calendar` and `library`). Tenko sends only that choice,
// draws every event and file and runs every command.
// - calendar parts: `sources` is the linked-calendars bar (left out, it still
//   shows a failure). `mini-month`, `undated` and `day-list` (the Schedule)
//   are the sidebar, in order. `month` (required), `week`, `day` and `agenda`
//   are the views offered, in switch order. The editor still opens on Month.
//   `events` holds the events and keeps its `details` tool.
// - calendar columns: what each event block shows, in order: `time` (its
//   start and end times), then `priority`, `recurrence` and `status` lines
//   under the title. Captions are at most 36 characters; the editor draws
//   each line itself.
// - library tools: `schedule`, `create` and `open`, in order (`create` and
//   `open` are required). An action left out follows in Tenko's order.
// - library parts: `heading` (the title and subtitle), then `favorites` and
//   `recent` (required) in order. Columns: type, size or modified after Name.
// A view Tenko cannot read (an unknown id, a missing required part) keeps
// Tenko's own editor. Keep `standard` first: it reproduces Tenko's layout.
const STANDARD: EditorView = EditorView {
    compact: false,
    tools: &[],
    columns: &[("time", "Time"), ("priority", "Priority"), ("recurrence", "Repeats")],
    parts: &[
        Part::of("sources", Kind::Summary),
        Part::of("mini-month", Kind::Summary),
        Part::of("undated", Kind::Summary),
        Part::of("day-list", Kind::Summary),
        Part::of("day", Kind::Summary),
        Part::of("week", Kind::Summary),
        Part::of("month", Kind::Summary),
        Part::of("agenda", Kind::Summary),
        Part { tools: &[Slot("details", "", "")], ..Part::of("events", Kind::Records) },
    ],
};

// Agenda first: the switch offers Agenda, Month and Week, the sidebar shows
// the Schedule above Undated without the mini month, and each event shows its
// time and status.
const AGENDA: EditorView = EditorView {
    compact: false,
    tools: &[],
    columns: &[("time", "Time"), ("status", "Status")],
    parts: &[
        Part::of("sources", Kind::Summary),
        Part::of("day-list", Kind::Summary),
        Part::of("undated", Kind::Summary),
        Part::of("agenda", Kind::Summary),
        Part::of("month", Kind::Summary),
        Part::of("week", Kind::Summary),
        Part { tools: &[Slot("details", "", "")], ..Part::of("events", Kind::Records) },
    ],
};

// The calendar library, the same for every choice: Tenko's actions in its
// order, the heading, Favorites then Recent, and Type, Size and Modified.
const LIBRARY: EditorView = EditorView {
    compact: false,
    tools: &[Slot("schedule", "", ""), Slot("create", "", ""), Slot("open", "", "")],
    columns: &[("type", "Type"), ("size", "Size"), ("modified", "Modified")],
    parts: &[
        Part::of("heading", Kind::Summary),
        Part::of("favorites", Kind::Records),
        Part::of("recent", Kind::Records),
    ],
};

/// The Calendar editor's and library's arrangement for one `editor-view`
/// choice. An unknown choice keeps Tenko's layout, and an editor this package
/// does not arrange gets none.
fn editor_view(editor: &str, choice: &str) -> Option<&'static EditorView> {
    match (editor, choice) {
        ("calendar", "agenda") => Some(&AGENDA),
        ("calendar", _) => Some(&STANDARD),
        ("library", _) => Some(&LIBRARY),
        _ => None,
    }
}

export_workspace!(view = editor_view, document = new_document, editor = editor_plan);
