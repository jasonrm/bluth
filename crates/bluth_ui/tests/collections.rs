use bluth::{Route, SignalKey};
use bluth_ui::{BulkActions, Button, Pager, Selection, SortDirection, SortHeader};

#[test]
fn sorting_announces_current_order_but_requests_the_next_order() {
    #[derive(Route)]
    #[route(GET "/newest")]
    struct Newest;
    let heading = SortHeader {
        direction: Some(SortDirection::Ascending),
        ..SortHeader::new("Date", Newest)
    }
    .to_string();
    assert!(heading.contains(r#"aria-sort="ascending""#));
    assert!(heading.contains(r#"data-on:click="@get('/newest')""#));
    assert!(
        !SortHeader::new("Date", Newest)
            .to_string()
            .contains("aria-sort")
    );
}

#[test]
fn missing_cursors_do_not_emit_actions() {
    #[derive(Route)]
    #[route(GET "/next")]
    struct Next;
    let pager = Pager::new(None, "Page 1 of 2", Some(Next)).to_string();
    assert!(pager.contains(" disabled>Previous</button>"));
    assert_eq!(pager.matches("data-on:click").count(), 1);
    assert!(pager.contains(r#"data-on:click="@get('/next')""#));
    assert!(pager.contains("Page 1 of 2"));
}

#[test]
fn arbitrary_string_ids_stay_out_of_datastar_expressions() {
    let selected = SignalKey::<Vec<String>>::new("selected");
    let ids = [
        String::from("a<&$other"),
        String::from("@post('/not-an-action')"),
    ];
    let input = Selection::new(selected, &ids, "Select <rows>").to_string();
    assert!(input.contains("a&lt;&amp;$other"));
    assert!(input.contains("Select &lt;rows&gt;"));
    assert_eq!(input.matches("@post").count(), 1);
    assert!(
        !input
            .split_once("data-effect=")
            .unwrap()
            .1
            .contains("@post")
    );
    assert!(input.contains("el.indeterminate"));
}

#[test]
fn empty_pages_and_empty_selections_cannot_trigger_actions() {
    let selected = SignalKey::<Vec<u32>>::new("selected");
    let empty = Selection::new(selected, [], "Select all").to_string();
    assert!(empty.contains(" disabled "));
    let actions = BulkActions::new(selected, Button::new("Archive")).to_string();
    assert!(actions.contains("data-attr:disabled="));
    assert!(actions.contains("$selected.length"));
}
