use axum::response::IntoResponse;
use bluth::datastar::{
    Event, On, PatchElements, PatchMode, Target, attr as ds_attr, bind, indicator, ref_, show,
};
use bluth::{Element, Route, RouteParams, Signal, Signals, View};

use crate::layout::AppLayout;

use super::ExamplePage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/examples/inline-card")]
pub struct InlineCardPageUrl;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/examples/inline-card/edit")]
pub struct InlineCardEditUrl;

#[derive(Debug, Clone, PartialEq, Eq, Route)]
#[route(GET "/examples/inline-card/view")]
pub struct InlineCardViewUrl {
    #[query]
    pub name: Option<String>,
    #[query]
    pub url: Option<String>,
    #[query]
    pub region: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(PUT "/examples/inline-card")]
pub struct InlineCardSaveUrl;

pub const WEBHOOK_CARD: Target<WebhookCard> = Target::new("ex-webhook-card");

#[derive(Debug, Clone, PartialEq, Eq, Signals)]
pub struct WebhookSignals {
    pub hook_name: String,
    pub hook_url: String,
    pub hook_region: String,
    pub hook_busy: bool,
}

impl Default for WebhookSignals {
    fn default() -> Self {
        Self {
            hook_name: "Order Events".to_owned(),
            hook_url: "https://hooks.bluth.dev/orders".to_owned(),
            hook_region: "us-west-2".to_owned(),
            hook_busy: false,
        }
    }
}

#[derive(Element)]
#[el(div, WEBHOOK_CARD, class = "space-y-4")]
pub enum WebhookCard {
    Read(WebhookReadView),
    Edit(WebhookEditForm),
}

#[derive(Element)]
#[el(div, class = "space-y-4")]
pub struct WebhookReadView {
    #[attr(signals)]
    pub signals: WebhookSignals,
    #[el(dl, class = "grid sm:grid-cols-2 gap-3")]
    pub fields: WebhookFieldList,
    #[el(div, class = "flex items-center gap-2 h-9")]
    #[default(WebhookReadActions::new())]
    pub actions: WebhookReadActions,
}

#[derive(Element)]
pub struct WebhookFieldList {
    #[el(div, class = "min-w-0 rounded bg-gray-800/70 p-3 space-y-1.5")]
    pub name: WebhookField,
    #[el(div, class = "min-w-0 rounded bg-gray-800/70 p-3 space-y-1.5")]
    pub region: WebhookField,
    #[el(div, class = "min-w-0 rounded bg-gray-800/70 p-3 space-y-1.5 sm:col-span-2")]
    pub url: WebhookField,
}

#[derive(Element)]
pub struct WebhookField {
    #[el(dt, class = "text-xs uppercase tracking-wide text-gray-400 leading-4")]
    pub label: &'static str,
    #[el(
        dd,
        class = "flex items-center h-9 px-3 rounded border border-transparent bg-gray-900/50 font-mono text-sm text-white overflow-hidden"
    )]
    #[el(span, class = "truncate")]
    pub value: String,
}

#[derive(Element)]
pub struct WebhookReadActions {
    #[el(
        button,
        type = "button",
        class = "h-9 rounded bg-green-700 hover:bg-green-600 px-3 text-sm text-white",
        indicator(WebhookSignals::HOOK_BUSY),
        ds_attr("disabled", WebhookSignals::HOOK_BUSY),
        On::new(Event::Click, InlineCardEditUrl)
    )]
    #[default("Edit Webhook")]
    pub edit: &'static str,
    #[el(
        span,
        class = "text-xs text-amber-300",
        show(WebhookSignals::HOOK_BUSY)
    )]
    #[default("Loading editor…")]
    pub loading: &'static str,
}

#[derive(Element)]
#[el(
    form,
    class = "space-y-4",
    indicator(WebhookSignals::HOOK_BUSY),
    On {
        prevent: true,
        ..On::new(Event::Submit, InlineCardSaveUrl)
    }
)]
pub struct WebhookEditForm {
    #[attr(signals)]
    pub signals: WebhookSignals,
    #[el(div, class = "grid sm:grid-cols-2 gap-3")]
    #[default(WebhookEditFields::new())]
    pub fields: WebhookEditFields,
    #[el(div, class = "flex items-center gap-2 h-9")]
    pub actions: WebhookEditActions,
}

#[derive(Element)]
pub struct WebhookEditFields {
    #[el(label, class = "min-w-0 block rounded bg-gray-800/70 p-3 space-y-1.5")]
    #[default(WebhookNameInput::new())]
    pub name: WebhookNameInput,
    #[el(label, class = "min-w-0 block rounded bg-gray-800/70 p-3 space-y-1.5")]
    #[default(WebhookRegionSelect::new())]
    pub region: WebhookRegionSelect,
    #[el(label, class = "min-w-0 block rounded bg-gray-800/70 p-3 space-y-1.5 sm:col-span-2")]
    #[default(WebhookUrlInput::new())]
    pub url: WebhookUrlInput,
}

#[derive(Element)]
pub struct WebhookNameInput {
    #[el(span, class = "block text-xs uppercase tracking-wide text-gray-400 leading-4")]
    #[default("Endpoint Name")]
    pub label: &'static str,
    #[el(
        input,
        type = "text",
        required = true,
        class = "w-full h-9 px-3 rounded border border-gray-700 bg-gray-900 font-mono text-sm text-white",
        ref_("hookNameInput"),
        bind(WebhookSignals::HOOK_NAME)
    )]
    pub input: (),
}

#[derive(Element)]
pub struct WebhookRegionSelect {
    #[el(span, class = "block text-xs uppercase tracking-wide text-gray-400 leading-4")]
    #[default("Delivery Region")]
    pub label: &'static str,
    #[el(
        select,
        class = "w-full h-9 px-3 rounded border border-gray-700 bg-gray-900 font-mono text-sm text-white",
        bind(WebhookSignals::HOOK_REGION)
    )]
    #[default(WebhookRegionOptions::new())]
    pub select: WebhookRegionOptions,
}

#[derive(Element)]
pub struct WebhookRegionOptions {
    #[el(option, value = "us-west-2")]
    #[default("us-west-2 (Oregon)")]
    pub us_west: &'static str,
    #[el(option, value = "us-east-1")]
    #[default("us-east-1 (Virginia)")]
    pub us_east: &'static str,
    #[el(option, value = "eu-central-1")]
    #[default("eu-central-1 (Frankfurt)")]
    pub eu_central: &'static str,
}

#[derive(Element)]
pub struct WebhookUrlInput {
    #[el(span, class = "block text-xs uppercase tracking-wide text-gray-400 leading-4")]
    #[default("Target HTTPS URL")]
    pub label: &'static str,
    #[el(
        input,
        type = "url",
        required = true,
        class = "w-full h-9 px-3 rounded border border-gray-700 bg-gray-900 font-mono text-sm text-white",
        bind(WebhookSignals::HOOK_URL)
    )]
    pub input: (),
}

#[derive(Element)]
pub struct WebhookEditActions {
    #[data]
    pub cancel_url: InlineCardViewUrl,
    #[el(
        button,
        type = "submit",
        class = "h-9 rounded bg-green-700 hover:bg-green-600 px-3 text-sm text-white",
        ds_attr("disabled", WebhookSignals::HOOK_BUSY)
    )]
    #[default("Save Changes")]
    pub save: &'static str,
    #[el(
        button,
        type = "button",
        class = "h-9 rounded bg-gray-700 hover:bg-gray-600 px-3 text-sm text-white",
        On::new(Event::Click, cancel_url.clone())
    )]
    #[default("Cancel")]
    pub cancel: &'static str,
    #[el(
        span,
        class = "text-xs text-amber-300",
        show(WebhookSignals::HOOK_BUSY)
    )]
    #[default("Saving…")]
    pub saving: &'static str,
}

const SOURCE: &str = r#"#[derive(Element)]
#[el(div, WEBHOOK_CARD, class = "space-y-4")]
pub enum WebhookCard {
    Read(WebhookReadView),
    Edit(WebhookEditForm),
}

// PUT /examples/inline-card receives typed WebhookSignals and morphs back to Read:
PatchElements {
    mode: PatchMode::Outer,
    view_transition: true,
    ..PatchElements::at(WEBHOOK_CARD, InlineCard::read_card(signals))
}"#;

pub const ATTRIBUTES: &[&str] = &[
    "data-signals",
    "data-bind",
    "data-indicator",
    "data-attr",
    "data-show",
    "data-ref",
    "data-on",
];

pub struct InlineCard;

impl InlineCard {
    pub fn read_card(signals: WebhookSignals) -> WebhookCard {
        let fields = WebhookFieldList {
            name: WebhookField {
                label: "Endpoint Name",
                value: signals.hook_name.clone(),
            },
            region: WebhookField {
                label: "Delivery Region",
                value: signals.hook_region.clone(),
            },
            url: WebhookField {
                label: "Target HTTPS URL",
                value: signals.hook_url.clone(),
            },
        };
        WebhookCard::Read(WebhookReadView::new(
            WebhookSignals {
                hook_busy: false,
                ..signals
            },
            fields,
        ))
    }

    pub fn edit_card(signals: WebhookSignals) -> WebhookCard {
        let cancel_url = InlineCardViewUrl {
            name: Some(signals.hook_name.clone()),
            url: Some(signals.hook_url.clone()),
            region: Some(signals.hook_region.clone()),
        };
        WebhookCard::Edit(WebhookEditForm::new(
            WebhookSignals {
                hook_busy: false,
                ..signals
            },
            WebhookEditActions::new(cancel_url),
        ))
    }

    pub fn page() -> ExamplePage<WebhookCard> {
        ExamplePage::new(
            "Inline Webhook Editor",
            "Toggle a webhook configuration card between read-only display and an inline edit form. State travels in typed Datastar signals and morphs back cleanly with view transitions.",
            ATTRIBUTES,
            Self::read_card(WebhookSignals::default()),
            SOURCE,
            None,
            Some((super::bulk_flags::BulkFlagsPageUrl.path(), "Feature Flag Console")),
        )
    }

    pub fn patch_card(card: WebhookCard) -> PatchElements<WebhookCard, Target<WebhookCard>> {
        PatchElements {
            mode: PatchMode::Outer,
            view_transition: true,
            ..PatchElements::at(WEBHOOK_CARD, card)
        }
    }

    pub async fn get(view: View<AppLayout>) -> impl IntoResponse {
        view.page("bluth — Inline Webhook Editor", Self::page())
    }

    pub async fn edit(Signal(signals): Signal<WebhookSignals>) -> impl IntoResponse {
        Self::patch_card(Self::edit_card(signals))
    }

    pub async fn view(
        RouteParams(InlineCardViewUrl { name, url, region }): RouteParams<InlineCardViewUrl>,
        Signal(signals): Signal<WebhookSignals>,
    ) -> impl IntoResponse {
        let restored = WebhookSignals {
            hook_name: name.unwrap_or(signals.hook_name),
            hook_url: url.unwrap_or(signals.hook_url),
            hook_region: region.unwrap_or(signals.hook_region),
            hook_busy: false,
        };
        Self::patch_card(Self::read_card(restored))
    }

    pub async fn save(Signal(mut signals): Signal<WebhookSignals>) -> impl IntoResponse {
        if signals.hook_name.trim().is_empty() {
            signals.hook_name = WebhookSignals::default().hook_name;
        }
        if signals.hook_url.trim().is_empty() {
            signals.hook_url = WebhookSignals::default().hook_url;
        }
        Self::patch_card(Self::read_card(signals))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bluth::testing::SseTranscript;

    #[test]
    fn inline_card_page_renders_read_view_and_signals() {
        let html = InlineCard::page().to_string();
        assert!(html.contains(r#"id="ex-webhook-card""#));
        assert!(html.contains(r#"data-signals="#));
        assert!(html.contains(r#"data-indicator="hookBusy""#));
        assert!(html.contains(r#"data-attr:disabled="$hookBusy""#));
        assert!(html.contains(r#"data-show="$hookBusy""#));
        assert!(html.contains(r#"data-on:click="@get('/examples/inline-card/edit')""#));
    }

    #[test]
    fn edit_card_renders_bound_form_and_put_submit() {
        let transcript: SseTranscript =
            InlineCard::patch_card(InlineCard::edit_card(WebhookSignals::default()))
                .to_string()
                .parse()
                .expect("transcript");
        let patch = transcript.patches()[0];
        assert_eq!(patch.selector.as_deref(), Some("#ex-webhook-card"));
        assert!(patch.view_transition);
        assert!(patch.elements.contains(r#"data-on:submit__prevent="@put('/examples/inline-card')""#));
        assert!(patch.elements.contains(r#"data-bind="hookName""#));
        assert!(patch.elements.contains(r#"data-bind="hookUrl""#));
        assert!(patch.elements.contains(r#"data-bind="hookRegion""#));
        assert!(patch.elements.contains(r#"data-ref="hookNameInput""#));
    }
}
