use bluth::datastar::signals;
use bluth::{Assign, Html, Signals, attr::class, el};
use bluth_ui::{BulkActions, Button, DataTable, Row, Selection, Td, Th};

#[derive(Default, Signals)]
struct Exports {
    selected: Vec<u32>,
}

pub(super) fn preview() -> impl Html {
    let header = Selection::new(Exports::SELECTED, [1, 2], "Select all exports");
    let row = |id, name| {
        Row((
            Td::new(Selection::new(Exports::SELECTED, [id], name)),
            Td::new(name),
        ))
    };
    let table = DataTable {
        label: Some("Exports"),
        ..DataTable::new(
            (Th(header), Th("Report")),
            (row(1, "Traffic"), row(2, "Revenue")),
        )
    };
    let clear = Button::action(
        Assign(Exports::SELECTED, Vec::<u32>::new()),
        "Clear selection",
    );
    el::div(
        (class("flex flex-col gap-3"), signals(Exports::default())),
        (table, BulkActions::new(Exports::SELECTED, clear)),
    )
}
