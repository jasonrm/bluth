use bluth::datastar::{Event, On, Target, bind};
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
    batch: String,
    raw_mode: bool,
    enabled: bool,
}

#[test]
fn generated_stylesheet_covers_theme_states_and_motion_without_preflight() {
    for rule in [
        "--bui-bg:",
        ":root[data-theme=\"light\"]",
        ".bg-bui-primary{background:var(--bui-primary)",
        ".bui-hover-primary:not(.pointer-events-none):hover",
        ".bui-focus:focus-visible",
        ".gap-2{gap:0.5rem",
        "z-index:60",
        ".bui-switch[aria-checked=\"true\"]::before",
        "@media (prefers-reduced-motion:reduce)",
    ] {
        assert!(STYLESHEET.contains(rule), "missing {rule}");
    }
    assert!(!STYLESHEET.contains("*,::before,::after"));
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
                style: ButtonStyle {
                    variant,
                    size,
                    disabled: false,
                },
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
    assert!(primary.contains("h-9 py-0 px-3.5"));
    assert!(primary.ends_with(r#"">Save</button>"#));

    let destructive = Button {
        style: ButtonStyle {
            variant: ButtonVariant::DestructiveOutline,
            size: ButtonSize::Xs,
            disabled: true,
        },
        disabled: true,
        class: "extra",
        ..Button::action(On::new(Event::Click, CloseModalUrl), "Delete")
    }
    .to_string();
    assert!(destructive.contains("bg-bui-danger-bg"));
    assert!(destructive.contains("h-7 py-0 px-2"));
    assert!(destructive.contains(r#"pointer-events-none cursor-not-allowed extra""#));
    assert!(destructive.contains(" disabled"));
    assert!(destructive.contains(r#"data-on:click="@post('/ui/close')""#));

    let switch = Switch::signal(FormSignals::RAW_MODE, "Raw text").to_string();
    assert!(switch.starts_with(r#"<button type="button" role="switch" class="bui-switch "#));
    assert!(switch.ends_with(r#"data-attr:aria-checked="String($rawMode)" data-on:click="$rawMode = !$rawMode">Raw text</button>"#));

    let link = TextLink::new(ItemsUrl { page: Some(2) }, "Next").to_string();
    assert!(link.starts_with(r#"<a href="/items?page=2" class="inline-flex "#));
    assert!(link.ends_with(r#"text-bui-xs">Next</a>"#));
}

#[test]
fn form_controls_sliders_and_fields_render_with_datastar_bindings() {
    let field = Field {
        hint: Some(FieldHint("Type a filter".to_string())),
        ..Field::labeled(
            "Search",
            TextInput::bound(bind(FormSignals::QUERY), "Filter..."),
        )
    }
    .to_string();
    assert!(field.contains(r#"class="flex flex-col gap-1.5""#));
    assert!(field.contains(r#"<label class="flex items-center justify-between gap-2 text-bui-xs font-medium text-bui-muted">Search</label>"#));
    assert!(field.contains(r#"data-bind="query""#));
    assert!(field.contains(r#"<p class="m-0 text-bui-xs text-bui-subtle">Type a filter</p>"#));

    let slider = ClampedSliderInput::clamped(
        "1",
        "64",
        "1000",
        "1",
        FormSignals::BATCH,
        bind(FormSignals::BATCH),
    )
    .to_string();
    assert!(slider.contains(r#"type="range" min="1" max="64" step="1""#));
    assert!(slider.contains(r#"data-attr:value="Math.min(64, Math.max(1, Number($batch) || 1))""#));
    assert!(slider.contains(r#"data-on:input="$batch = el.value""#));
    assert!(slider.contains(r#"type="number""#));
    assert!(slider.contains(r#"min="1" max="1000" step="1""#));
    assert!(slider.contains(r#"bui-slider-number"#));

    let checkbox = CheckboxField::bound(bind(FormSignals::ENABLED), "Enabled").to_string();
    assert!(checkbox.contains(r#"type="checkbox" data-bind="enabled""#));
    assert!(checkbox.contains("<span>Enabled</span>"));
}

#[test]
fn surfaces_tables_pagers_notices_and_modal_host_render_cleanly() {
    const NOTICE: Target = Target::new("global-notice");
    const MODAL: Target = Target::new("app-modal");

    let card = Card::new((
        CardHeader::new(
            (CardTitle("Jobs"), CardDescription("Live queue")),
            Badge::new("3"),
        ),
        CardContent::new(DataTable::new(TableInner {
            head: (Th("ID"), Th("Status")),
            body: Td::new("#1"),
        })),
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

    let notice_sse =
        NoticeSlot::patch(NOTICE, AlertVariant::Success, "Saved", "All changes saved.").to_string();
    let transcript: SseTranscript = notice_sse.parse().expect("parse notice");
    let html = &transcript.patches()[0].elements;
    assert!(html.contains(r#"id="global-notice""#));
    assert!(html.contains(r#"bg-bui-success-bg border-bui-success text-bui-success-fg"#));
    assert!(html.contains("All changes saved."));

    let modal_open = ModalHost {
        target: MODAL,
        dialog: Some(ModalDialog::dismissible(
            CloseModalUrl,
            (
                ModalHeader {
                    title: CardTitle("Confirm"),
                    actions: Button::action(On::new(Event::Click, CloseModalUrl), "Close"),
                },
                ModalBody::new("Are you sure?"),
                ModalFooter::new("Footer"),
            ),
        )),
    }
    .to_string();
    assert!(modal_open.contains(r#"id="app-modal""#));
    assert!(modal_open.contains(r#"role="dialog" aria-modal="true""#));
    assert!(modal_open.contains(r#"data-on:click="if (evt.target === el) @post('/ui/close')""#));

    let modal_close = ModalHost::close(MODAL).to_string();
    assert!(modal_close.contains(r#"<div id="app-modal" class="empty:hidden"></div>"#));
}

#[test]
fn sheets_popovers_command_collapsible_skeleton_and_toasts_render_cleanly() {
    const SHEET: Target = Target::new("task-sheet");
    const COMMAND: Target = Target::new("cmd-host");
    const TOAST: Target = Target::new("app-toast");

    let sheet_open = SheetHost {
        target: SHEET,
        sheet: Some(SheetDialog::dismissible(
            SheetSide::Right,
            CloseModalUrl,
            (
                SheetHeader::new(CardTitle("Task #42"), Button::new("Close")),
                SheetBody::new("Details"),
                SheetFooter::new("Actions"),
            ),
        )),
    }
    .to_string();
    assert!(sheet_open.contains(r#"id="task-sheet""#));
    assert!(sheet_open.contains("justify-end"));
    assert!(sheet_open.contains("[border-left:1px_solid_var(--bui-border)] w-[min(32rem,100vw)]"));
    assert!(sheet_open.contains(r#"data-on:click="if (evt.target === el) @post('/ui/close')""#));
    assert!(
        SheetHost::close(SHEET)
            .to_string()
            .contains(r#"<div id="task-sheet" class="empty:hidden"></div>"#)
    );

    let popover = Popover::signal(
        FormSignals::ENABLED,
        Button::new("Menu"),
        DropdownMenu::new((
            MenuLabel("Actions"),
            MenuItem::action(On::new(Event::Click, CloseModalUrl), "Rename"),
            MenuSeparator,
            MenuItem {
                style: MenuItemStyle {
                    variant: MenuItemVariant::Destructive,
                    disabled: false,
                },
                ..MenuItem::new("Delete")
            },
        )),
    )
    .to_string();
    assert!(popover.contains(r#"data-on:click__outside="$enabled = false""#));
    assert!(
        popover.contains(r#"data-on:keydown__window="if (evt.key === 'Escape') $enabled = false""#)
    );
    assert!(popover.contains(r#"data-show="$enabled""#));
    assert!(popover.contains(r#"role="menu""#));
    assert!(popover.contains(r#"bui-focus-visible-bg-danger"#));

    let command = CommandHost {
        target: COMMAND,
        dialog: Some(CommandDialog::dismissible(
            CloseModalUrl,
            (
                CommandInput::bound(bind(FormSignals::QUERY), "Search tasks..."),
                CommandList::new(CommandGroup {
                    heading: "Tasks",
                    items: (
                        CommandItem {
                            style: CommandItemStyle { selected: true },
                            ..CommandItem::action(On::new(Event::Click, CloseModalUrl), "Fix CSP")
                        },
                        CommandEmpty("No results"),
                    ),
                }),
            ),
        )),
    }
    .to_string();
    assert!(command.contains(r#"id="cmd-host""#));
    assert!(command.contains(r#"class="w-full h-11"#));
    assert!(command.contains(r#"data-bind="query""#));
    assert!(command.contains(r#"[outline:none] bg-bui-secondary"#));
    assert!(
        CommandHost::close(COMMAND)
            .to_string()
            .contains(r#"<div id="cmd-host" class="empty:hidden"></div>"#)
    );

    let disclosure = Collapsible::new("Telemetry", Skeleton::default()).to_string();
    assert!(disclosure.contains(r#"data-preserve-attr="open""#));
    assert!(disclosure.contains(r#"class="rounded-bui-md border"#));
    assert!(disclosure.contains(r#"bui-pulse h-3.5 w-full"#));

    let toast_sse = ToastSlot::patch(
        TOAST,
        AlertVariant::Success,
        Some("Saved"),
        "Policy updated.",
    )
    .to_string();
    let transcript: SseTranscript = toast_sse.parse().expect("parse toast");
    let html = &transcript.patches()[0].elements;
    assert!(html.contains(r#"id="app-toast""#));
    assert!(html.contains(r#"bg-bui-success-bg border-bui-success text-bui-success-fg"#));
    assert!(html.contains("Policy updated."));
    assert!(ToastSlot::clear(TOAST)
        .to_string()
        .contains(r#"<div id="app-toast" class="fixed bottom-5 left-1/2 [transform:translateX(-50%)] [z-index:70] [max-width:min(32rem,calc(100vw_-_2rem))] pointer-events-none empty:hidden"></div>"#));
}
