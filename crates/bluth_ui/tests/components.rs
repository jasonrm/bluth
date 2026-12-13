use bluth::datastar::Target;
use bluth::testing::SseTranscript;
use bluth::{Route, Signals};

use bluth_ui::*;

#[derive(Debug, Clone, Copy, Route)]
#[route(POST "/ui/close")]
struct CloseModalUrl;

#[derive(Debug, Clone, Copy, Route)]
#[route(GET "/items")]
struct ItemsUrl {
    #[query]
    page: Option<u32>,
}

#[derive(Default, Signals)]
struct FormSignals {
    query: String,
    error: String,
    batch: i64,
    raw_mode: bool,
    enabled: bool,
}

#[test]
fn remote_autocomplete_pairs_the_binding_and_destination_without_a_filter_pattern() {
    let input = Autocomplete::remote("Task", FormSignals::QUERY, ItemsUrl { page: None });
    let html = input.to_string();
    assert!(html.contains(r#"data-bind="query""#));
    assert!(html.contains(r#"id="query-results""#));
    assert!(html.contains("@get('/items', {payload: {[el.id]: evt.detail}})"));
    assert!(!html.contains("filterSignals"));
}

#[test]
fn context_dependent_lookups_keep_the_explicit_request_filter() {
    use bluth::datastar::{ActionOptions, ActionRequest, SignalFilter};

    let request = ActionRequest::new(
        ItemsUrl { page: Some(2) },
        ActionOptions {
            filter_signals: SignalFilter {
                include: Some("^(query|batch)$"),
                ..SignalFilter::default()
            },
            ..ActionOptions::default()
        },
    );
    let results = Suggestions {
        key: FormSignals::QUERY,
        query: String::new(),
        items: (),
    };
    let input = Autocomplete::from((
        "Task",
        FormSignals::QUERY,
        results,
        Lookup::Request(request),
    ));
    let html = input.to_string();
    assert!(html.contains("/items?page=2"));
    assert!(html.contains("include: /^(query|batch)$/"));
    assert!(!html.contains("payload:"));
}

#[test]
fn empty_states_accept_actions_without_a_dummy_argument() {
    let empty = EmptyState::new("No tasks", "You are caught up.");
    assert!(!empty.to_string().contains("<button"));
    let create = EmptyState::from(("No tasks", "Start here.", Button::new("Add task")));
    assert!(create.to_string().contains(">Add task</button>"));
}

#[test]
fn server_suggestions_escape_both_the_query_and_the_matching_labels() {
    let group = Suggestions {
        key: FormSignals::QUERY,
        query: "A & \"B\"".into(),
        items: [Suggestion("<Boston>")],
    };
    let patch = bluth::datastar::PatchElements::new(group).to_string();
    assert!(patch.contains(r#"id="query-results""#));
    assert!(patch.contains(r#"data-query="A &amp; &quot;B&quot;""#));
    assert!(patch.contains("&lt;Boston&gt;"));
    assert!(!patch.contains("<input"));
}

#[test]
fn toolbar_hints_and_pressed_state_compose_with_native_buttons() {
    let tool = Tooltip::new(Button::new("Export"), "Export <file>");
    let toolbar = Toolbar::new("File actions", tool).to_string();
    assert!(toolbar.contains(r#"role="toolbar""#));
    assert!(toolbar.contains(r#"aria-label="File actions""#));
    assert!(toolbar.contains(r#"role="tooltip">Export &lt;file&gt;"#));

    let toggle = Button::from(("Raw text", Pressed(FormSignals::RAW_MODE))).to_string();
    assert!(toggle.contains(r#"data-attr:aria-pressed="String($rawMode)""#));
    assert!(toggle.contains(r#"data-on:click="$rawMode = !$rawMode""#));
}

#[test]
fn checkbox_presentation_and_input_attributes_are_independent() {
    let field = CheckboxField {
        class: "report-option",
        disabled: true,
        ..CheckboxField::from((
            FormSignals::ENABLED,
            "Charts & comments",
            (
                bluth::attr::name("charts"),
                bluth::attr::aria("describedby", "summary"),
            ),
        ))
    }
    .to_string();
    assert!(
        field.starts_with(
            r#"<label class="bui-checkbox bui-xs report-option"><input type="checkbox""#
        )
    );
    assert!(field.contains(r#"data-bind="enabled""#));
    assert!(field.contains(" disabled"));
    assert!(field.contains(r#"name="charts" aria-describedby="summary""#));
    assert!(field.ends_with("><span>Charts &amp; comments</span></label>"));
}

#[test]
fn generated_stylesheet_covers_theme_states_and_motion_without_preflight() {
    for rule in [
        "--bui-bg:",
        ":root[data-theme=\"light\"]",
        ".bg-bui-primary{background:var(--bui-primary)",
        ".bui-hover-primary:not(:disabled):hover",
        ".bui-focus:focus-visible",
        ".gap-2{gap:0.5rem",
        ".bui-dialog::backdrop",
        ".bui-checkbox",
        ".bui-toolbar",
        ".bui-hint",
        "@keyframes bui-shimmer",
        ".bui-switch[aria-checked=\"true\"]::before",
        "@media (prefers-reduced-motion:reduce)",
    ] {
        assert!(STYLESHEET.contains(rule), "missing {rule}");
    }
    assert!(!STYLESHEET.contains("*,::before,::after"));
    assert!(!STYLESHEET.contains("border-shape:"));
    assert!(!STYLESHEET.contains(".punched"));
    assert!(!STYLESHEET.contains(".bui-pill"));
}

#[test]
fn every_button_variant_and_size_has_generated_selectors() {
    let css = STYLESHEET.replace('\\', "");
    for variant in [
        ButtonVariant::Primary,
        ButtonVariant::Secondary,
        ButtonVariant::Outline,
        ButtonVariant::Ghost,
        ButtonVariant::Destructive,
        ButtonVariant::DestructiveOutline,
    ] {
        for size in [
            ButtonSize::Xs,
            ButtonSize::Sm,
            ButtonSize::Md,
            ButtonSize::Lg,
            ButtonSize::Icon,
        ] {
            let html = Button {
                variant,
                size,
                ..Button::new("Save")
            }
            .to_string();
            let (_, rest) = html.split_once("class=\"").expect("button classes");
            let (classes, _) = rest.split_once('"').expect("end of classes");
            for token in classes.split_ascii_whitespace() {
                assert!(
                    css.contains(&format!(".{token}{{")) || css.contains(&format!(".{token}:")),
                    "no generated selector for {token} in {variant:?} {size:?}"
                );
            }
        }
    }
}

#[test]
fn buttons_links_and_typed_switch_render_cleanly() {
    let primary = Button::new("Save").to_string();
    assert!(primary.starts_with(r#"<button type="button" class="bui-control inline-flex "#));
    assert!(primary.contains("bg-bui-primary text-bui-primary-fg"));
    assert!(primary.contains("bui-md py-1 px-3.5"));
    assert!(primary.ends_with(r#"">Save</button>"#));

    let destructive = Button {
        variant: ButtonVariant::DestructiveOutline,
        size: ButtonSize::Xs,
        disabled: true,
        class: "extra",
        ..Button::action(CloseModalUrl, "Delete")
    }
    .to_string();
    assert!(destructive.contains("bg-bui-danger-bg"));
    assert!(destructive.contains("bui-xs py-1 px-2"));
    assert!(destructive.contains(r#"gap-1 extra""#));
    assert!(destructive.contains(" disabled"));
    assert!(destructive.contains(r#"data-on:click="@post('/ui/close')""#));

    let switch = Switch::new(FormSignals::RAW_MODE, "Raw text").to_string();
    assert!(switch.contains(r#"role="switch""#));
    assert!(switch.contains(
        r#"data-attr:aria-checked="String($rawMode)" data-on:click="$rawMode = !$rawMode""#
    ));

    let link = TextLink::new(ItemsUrl { page: Some(2) }, "Next").to_string();
    assert!(link.contains(r#"href="/items?page=2""#));
    assert!(link.contains(r#"class="inline-flex "#));
    assert!(link.contains("text-bui-xs"));
    assert!(link.ends_with(">Next</a>"));
}

#[test]
fn form_controls_sliders_and_fields_render_with_datastar_bindings() {
    let field = Field {
        hint: Some(FieldHint("Type a filter")),
        ..Field::new("Search", TextInput::new(FormSignals::QUERY))
    }
    .to_string();
    assert!(field.contains(r#"class="flex flex-col gap-1.5""#));
    assert!(field.contains(r#"<span class="flex items-center justify-between gap-2 text-bui-xs font-medium text-bui-muted">Search</span>"#));
    assert!(field.contains(r#"data-bind="query""#));
    assert!(
        field.contains(r#"<span class="m-0 text-bui-xs text-bui-subtle">Type a filter</span>"#)
    );

    let slider = SliderInput {
        slider_max: Some(64),
        ..SliderInput::new("Batch", FormSignals::BATCH, 1, 1000)
    }
    .to_string();
    assert!(slider.contains(r#"type="range" min="1" max="64" step="1""#));
    assert!(slider.contains(r#"data-effect="el.value = $batch""#));
    assert!(slider.contains(r#"data-on:input="$batch = el.valueAsNumber""#));
    assert!(slider.contains(r#"type="number""#));
    assert!(slider.contains(r#"min="1" max="1000" step="1""#));
    assert!(slider.contains(r#"bui-slider-number"#));

    let checkbox = CheckboxField::new(FormSignals::ENABLED, "Enabled").to_string();
    assert!(checkbox.contains(r#"type="checkbox" data-bind="enabled""#));
    assert!(checkbox.contains("<span>Enabled</span>"));
}

#[test]
fn surfaces_tables_pagers_notices_and_modal_host_render_cleanly() {
    let notice = NoticeSlot::new("global-notice");

    let card = Card::new((
        CardHeader::new(
            (CardTitle("Jobs"), CardDescription("Live queue")),
            Badge::new("3"),
        ),
        CardContent::new(DataTable::new(
            (Th("ID"), Th("Status")),
            Row((Td::new("#1"), Td::new("Ready"))),
        )),
        CardFooter::new(CursorPager::links(
            Some(ItemsUrl { page: None }),
            Some(ItemsUrl { page: Some(1) }),
            Some(ItemsUrl { page: Some(3) }),
            "Page 2",
        )),
    ))
    .to_string();
    assert!(card.contains(r#"class="rounded-bui-lg border"#));
    assert!(card.contains(r#"class="w-full overflow-x-auto"#));
    assert!(card.contains(r#"href="/items?page=3""#));

    let notice_sse = notice
        .patch(Some(Alert {
            variant: AlertVariant::Success,
            title: Some("Saved"),
            ..Alert::new("All changes saved.")
        }))
        .to_string();
    let transcript: SseTranscript = notice_sse.parse().expect("parse notice");
    let html = &transcript.patches()[0].elements;
    assert!(html.contains(r#"id="global-notice""#));
    assert!(html.contains(r#"bg-bui-success-bg border-bui-success text-bui-success-fg"#));
    assert!(html.contains("All changes saved."));

    const MODAL: Dialog<Modal<&str>, CloseModalUrl> =
        Dialog::new("app-modal", "Confirm", CloseModalUrl);
    let open = MODAL.patch(Some(Modal("Are you sure?"))).to_string();
    assert!(open.contains(r#"<dialog id="app-modal" aria-label="Confirm""#));
    assert!(open.contains("el.showModal()"));
    assert!(open.contains("data-on:cancel__prevent"));
    assert!(open.contains(r#"data-on:click="if (evt.target === el) @post('/ui/close')""#));
    let close = MODAL.patch(None).to_string();
    assert!(close.contains(r#"<dialog id="app-modal""#));
    assert!(close.contains(r#"data-init="el.close()""#));
}

#[test]
fn sheets_popovers_command_collapsible_skeleton_and_toasts_render_cleanly() {
    let toast = ToastSlot::new("app-toast");
    let sheet = Sheet::new((
        DialogHeader::new(CardTitle("Task #42"), Button::new("Close")),
        DialogBody::new("Details"),
        DialogFooter::new("Actions"),
    ))
    .to_string();
    assert!(
        sheet.contains("ml-auto [border-left:1px_solid_var(--bui-border)] w-[min(32rem,100vw)]")
    );

    let popover = Popover::new(
        FormSignals::ENABLED,
        "Menu",
        DropdownMenu::new((
            MenuLabel("Actions"),
            MenuItem::action(CloseModalUrl, "Rename"),
            MenuSeparator,
            MenuItem {
                variant: MenuItemVariant::Destructive,
                ..MenuItem::new("Delete")
            },
        )),
    )
    .to_string();
    assert!(popover.contains(r#"data-on:click__outside="$enabled = false""#));
    assert!(popover.contains("evt.key === 'Escape'"));
    assert!(popover.contains(r#"data-on:click="$enabled = !$enabled""#));
    assert!(popover.contains(r#"data-attr:aria-expanded="String($enabled)""#));
    assert!(popover.contains(r#"aria-controls="enabled""#));
    assert!(popover.contains(r#"data-show="$enabled""#));
    assert!(popover.contains(r#"role="group""#));
    assert!(popover.contains(r#"bui-focus-visible-bg-danger"#));

    let command = CommandPanel::new(
        FormSignals::QUERY,
        CommandGroup {
            heading: "Tasks",
            items: CommandItem {
                disabled: true,
                ..CommandItem::action(CloseModalUrl, "Fix CSP")
            },
        },
    )
    .to_string();
    assert!(command.contains(r#"class="w-full h-11"#));
    assert!(command.contains(r#"data-bind="query""#));
    assert!(command.contains(" disabled"));
    assert!(command.contains("data-on:keydown"));
    assert!(command.contains("data-effect"));

    let disclosure = Collapsible::new("Telemetry", Skeleton::default()).to_string();
    assert!(disclosure.contains(r#"data-preserve-attr="open""#));
    assert!(disclosure.contains(r#"class="rounded-bui-md border"#));
    assert!(disclosure.contains(r#"bui-skeleton h-3.5 w-full"#));

    let toast_sse = toast
        .patch(Some(Toast {
            variant: AlertVariant::Success,
            ..Toast::new(ToastContent {
                title: Some("Saved"),
                message: "Policy updated.",
            })
        }))
        .to_string();
    let transcript: SseTranscript = toast_sse.parse().expect("parse toast");
    let html = &transcript.patches()[0].elements;
    assert!(html.contains(r#"id="app-toast""#));
    assert!(html.contains(r#"bg-bui-success-bg border-bui-success text-bui-success-fg"#));
    assert!(html.contains("Policy updated."));
    assert!(ToastSlot::<&str>::new("app-toast").patch(None)
        .to_string()
        .contains(r#"<div id="app-toast" role="status" aria-live="polite" aria-atomic="true" class="fixed bottom-5 left-1/2 [transform:translateX(-50%)] [z-index:70] [max-width:min(32rem,calc(100vw_-_2rem))] pointer-events-none w-max"></div>"#));
}

#[test]
fn validation_owns_the_binding_error_relationship_and_timing() {
    let input = ValidatedField {
        kind: InputKind::Email,
        ..ValidatedField::new(
            "Email",
            FormSignals::QUERY,
            FormSignals::ERROR,
            CloseModalUrl,
        )
    }
    .to_string();
    for attr in [
        r#"type="email""#,
        r#"data-bind="query""#,
        r#"id="error-label""#,
        r#"aria-labelledby="error-label""#,
        r#"aria-describedby="error""#,
        r#"data-attr:aria-invalid="String(Boolean($error))""#,
        "data-on:input__debounce.300ms",
        r#"id="error""#,
        r#"data-text="$error""#,
    ] {
        assert!(input.contains(attr), "missing {attr} in {input}");
    }
    let label = String::from("Account");
    let select = Select::new(
        FormSignals::QUERY,
        (
            SelectOption::new(1u32, label.as_str()),
            SelectOption::new(2u32, "Team"),
        ),
    );
    assert!(
        select
            .to_string()
            .contains(r#"<option value="1">Account</option>"#)
    );
}

#[test]
fn a_confirmation_submits_only_through_its_form() {
    let prompt = Confirmation::new("Proceed?", CloseModalUrl, "Confirm");
    let form = Form {
        pending: Some(FormSignals::ENABLED),
        ..Form::new(CloseModalUrl, prompt)
    }
    .to_string();
    assert!(form.contains("data-on:submit__prevent"));
    assert!(form.contains(r#"data-indicator="enabled""#));
    assert!(form.contains(r#"type="button" autofocus"#));
    assert_eq!(form.matches(r#"type="submit""#).count(), 1);
    assert_eq!(form.matches("data-on:click").count(), 1);
}

#[test]
fn targeted_tables_keep_their_header_and_search_is_independent() {
    let search = SearchField {
        debounce: std::time::Duration::from_millis(450),
        ..SearchField::new("Find tasks", FormSignals::QUERY, CloseModalUrl)
    }
    .to_string();
    assert!(search.contains("data-on:input__debounce.450ms"));
    assert!(search.contains(r#"data-bind="query""#));
    let table = DataTable {
        target: Some(Target::new("tasks")),
        label: Some("Tasks"),
        ..DataTable::new(Th("Title"), Row(Td::new("Report")))
    };
    let patch = bluth::datastar::PatchElements::new(table).to_string();
    assert!(patch.contains(r#"<div id="tasks""#));
    assert!(patch.contains(r#"aria-label="Tasks""#));
    assert!(patch.contains("<thead"));
    assert!(patch.contains(">Report</td>"));
    assert!(!patch.contains("<input"));
}

#[test]
fn native_state_and_borrowed_content_do_not_need_style_objects() {
    let title = String::from("Account");
    let tab = TabLink {
        active: true,
        ..TabLink::new(ItemsUrl { page: None }, title.as_str())
    }
    .to_string();
    assert!(tab.contains(r#"aria-current="page""#));
    assert!(tab.contains("bg-bui-secondary"));
    assert!(
        !SidebarLink::new("/", "Home")
            .to_string()
            .contains("aria-current")
    );
    assert!(
        LoadingState::new(title.as_str())
            .to_string()
            .contains(r#"role="status""#)
    );
    let badge = Badge {
        mono: true,
        ..Badge::new(title.as_str())
    };
    let card = Card {
        clip: true,
        ..Card::new(badge)
    }
    .to_string();
    assert!(card.contains("overflow-hidden"));
    assert!(card.contains("font-bui-mono"));
    let number = NumberInput {
        min: Some(1),
        ..NumberInput::new(FormSignals::BATCH)
    };
    assert!(number.to_string().contains(r#"data-bind="batch""#));
    assert!(
        Textarea::new(FormSignals::QUERY)
            .to_string()
            .contains(r#"data-bind="query""#)
    );
}
