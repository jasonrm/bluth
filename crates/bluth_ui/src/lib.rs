pub mod alert;
pub mod badge;
pub mod button;
pub mod card;
pub mod form;
pub mod modal;
pub mod nav;
pub mod table;

pub const STYLESHEET: &str = include_str!("../assets/bluth-ui.css");

pub use alert::{Alert, AlertStyle, AlertVariant, NoticeSlot};
pub use badge::{Badge, BadgeStyle, BadgeVariant};
pub use button::{
    AriaBool, Button, ButtonLink, ButtonSize, ButtonStyle, ButtonVariant, SignalSwitchAttrs,
    SubmitButton, Switch, TextLink, TextLinkSize, TextLinkStyle,
};
pub use card::{Card, CardContent, CardDescription, CardFooter, CardHeader, CardStyle, CardTitle};
pub use form::{
    AssignInputValue, CheckboxField, ClampExpr, ClampedSliderInput, ControlSize, ControlStyle,
    Field, FieldHint, InputStyle, NumberInput, Select, SelectOption, SelectStyle, SliderInput,
    SubPanel, TextInput, Textarea,
};
pub use modal::{BackdropDismiss, ModalBody, ModalDialog, ModalFooter, ModalHeader, ModalHost};
pub use nav::{
    CursorPager, EmptyState, LoadingState, PageHeader, PageHeading, PagerLinks, Separator,
    SidebarGroup, SidebarLink, SidebarLinkStyle, StatCard, TabBar, TabLink, TabLinkStyle,
};
pub use table::{DataTable, TableInner, Td, Th};

#[cfg(test)]
mod tests {
    use bluth::datastar::{Event, On, Target, bind};
    use bluth::testing::SseTranscript;
    use bluth::{Route, Signals};

    use super::*;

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
    fn stylesheet_exposes_theme_tokens_and_component_classes() {
        assert!(STYLESHEET.contains("--bui-bg"));
        assert!(STYLESHEET.contains(".bui-btn-primary"));
        assert!(STYLESHEET.contains(".bui-modal-backdrop"));
    }

    #[test]
    fn buttons_links_and_typed_switch_render_cleanly() {
        let primary = Button::new("Save").to_string();
        assert_eq!(
            primary,
            r#"<button type="button" class="bui-btn bui-btn-primary bui-btn-md">Save</button>"#
        );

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
        assert!(destructive.contains(r#"class="bui-btn bui-btn-destructive-outline bui-btn-xs bui-disabled extra""#));
        assert!(destructive.contains(" disabled"));
        assert!(destructive.contains(r#"data-on:click="@post('/ui/close')""#));

        let switch = Switch::signal(FormSignals::RAW_MODE, "Raw text").to_string();
        assert_eq!(
            switch,
            r#"<button type="button" role="switch" class="bui-switch" data-attr:aria-checked="String($rawMode)" data-on:click="$rawMode = !$rawMode">Raw text</button>"#
        );

        let link = TextLink::new(ItemsUrl { page: Some(2) }, "Next").to_string();
        assert_eq!(
            link,
            r#"<a href="/items?page=2" class="bui-link bui-link-sm">Next</a>"#
        );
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
        assert!(field.contains(r#"class="bui-field""#));
        assert!(field.contains(r#"<label class="bui-field-label">Search</label>"#));
        assert!(field.contains(r#"data-bind="query""#));
        assert!(field.contains(r#"<p class="bui-field-hint">Type a filter</p>"#));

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
            CardHeader::new((CardTitle("Jobs"), CardDescription("Live queue")), Badge::new("3")),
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
        assert!(card.contains(r#"class="bui-card""#));
        assert!(card.contains(r#"class="bui-table-wrap""#));
        assert!(card.contains(r#"href="/items?page=3""#));

        let notice_sse = NoticeSlot::patch(NOTICE, AlertVariant::Success, "Saved", "All changes saved.")
            .to_string();
        let transcript: SseTranscript = notice_sse.parse().expect("parse notice");
        let html = &transcript.patches()[0].elements;
        assert!(html.contains(r#"id="global-notice""#));
        assert!(html.contains(r#"class="bui-alert bui-alert-success""#));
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
        assert!(modal_close.contains(r#"<div id="app-modal" class="bui-modal-host"></div>"#));
    }
}
