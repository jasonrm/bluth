use std::sync::atomic::{AtomicU32, Ordering};

use axum::response::IntoResponse;
use bluth::datastar::{
    ActionOptions, ActionRequest, Deferred, Event, Ignore, KeyedTarget, LoadTrigger, On,
    PatchElements, PatchMode, RemoveElements, RequestCancellation, RetryStrategy, Selector,
    Target, ignore_morph, preserve_attr,
};
use bluth::{Element, Route, RouteParams};

use super::ExampleCard;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(POST "/reference/cards")]
pub struct AddCardUrl;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(DELETE "/reference/cards/{card_id}")]
pub struct DeleteCardUrl {
    pub card_id: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/reference/lazy")]
pub struct LazyPanelUrl;

pub const CARD_LIST: Target = Target::new("ref-cards");
pub const CARD_ITEM: KeyedTarget<u32, DemoCard> = KeyedTarget::new("ref-card-");
pub const LAZY_PANEL: Target<&'static str> = Target::new("ref-lazy-panel");

static NEXT_CARD_ID: AtomicU32 = AtomicU32::new(3);

#[derive(Element)]
#[el(li, CARD_ITEM.at(*id), class = "flex items-center justify-between rounded bg-gray-800 px-3 py-2 text-sm")]
pub struct DemoCard {
    #[data]
    pub id: u32,
    #[el(span)]
    pub label: String,
    #[el(
        button,
        type = "button",
        class = "text-rose-400 hover:text-rose-300 text-xs",
        On::new(Event::Click, DeleteCardUrl::new(*id))
    )]
    #[default("Remove")]
    pub remove: &'static str,
}

#[derive(Element)]
#[el(div, class = "space-y-4")]
pub struct MorphingPlayground {
    #[el(div, class = "flex flex-wrap gap-2 items-center")]
    #[default(MorphingActions::new())]
    actions: MorphingActions,
    #[el(ul, CARD_LIST, class = "space-y-2")]
    #[default(vec![
        DemoCard::new(1, "Card #1 — keyed RemoveElements target".to_owned()),
        DemoCard::new(2, "Card #2 — click Remove to delete via SSE".to_owned()),
    ])]
    cards: Vec<DemoCard>,
    #[el(
        details,
        open = true,
        class = "rounded bg-gray-800/70 p-3 text-sm text-gray-300",
        preserve_attr("open")
    )]
    #[default(PreservedDetails::new())]
    preserved: PreservedDetails,
    #[el(div, class = "grid sm:grid-cols-2 gap-3 text-xs text-gray-400")]
    #[default(IgnoreBoxes::new())]
    ignores: IgnoreBoxes,
    #[el(div, class = "rounded bg-gray-800/70 p-3 text-sm text-cyan-300")]
    #[default(Deferred {
        trigger: LoadTrigger::Visible,
        ..Deferred::new(LAZY_PANEL, LazyPanelUrl, "Waiting until visible…")
    })]
    lazy: Deferred<&'static str, LazyPanelUrl, &'static str>,
}

#[derive(Element)]
struct MorphingActions {
    #[el(
        button,
        type = "button",
        class = "rounded bg-green-700 px-3 py-1.5 text-white text-sm",
        On::new(
            Event::Click,
            ActionRequest::new(
                AddCardUrl,
                ActionOptions {
                    request_cancellation: RequestCancellation::Disabled,
                    retry: Some(RetryStrategy::Never),
                    ..ActionOptions::default()
                },
            )
        )
    )]
    #[default("Append card (PatchElements)")]
    add: &'static str,
}

#[derive(Element)]
struct PreservedDetails {
    #[el(summary, class = "cursor-pointer font-medium text-white")]
    #[default("data-preserve-attr=\"open\" (stays open across morphs)")]
    summary: &'static str,
    #[el(p, class = "mt-2 text-gray-400")]
    #[default("Toggle this disclosure; Datastar preserves the `open` attribute on morph.")]
    body: &'static str,
}

#[derive(Element)]
struct IgnoreBoxes {
    #[el(
        div,
        class = "rounded border border-gray-700 p-2",
        Ignore { self_only: true, ..Ignore::new() }
    )]
    #[default("data-ignore__self skips Datastar processing on this element only.")]
    ignore_self: &'static str,
    #[el(
        div,
        class = "rounded border border-gray-700 p-2",
        ignore_morph(true)
    )]
    #[default("data-ignore-morph preserves this subtree untouched during DOM morphing.")]
    ignore_morph_box: &'static str,
}

const MORPHING_SOURCE: &str = r#"Ignore { self_only: true, ..Ignore::new() }
ignore_morph(true)
preserve_attr("open")
Deferred { trigger: LoadTrigger::Visible, ..Deferred::new(LAZY_PANEL, LazyPanelUrl, "Waiting…") }
ActionRequest::new(AddCardUrl, ActionOptions { request_cancellation: RequestCancellation::Disabled, retry: Some(RetryStrategy::Never), ..ActionOptions::default() })
PatchElements { selector: Some(CARD_LIST.selector()), mode: PatchMode::Append, view_transition: true, view_transition_selector: Some(CARD_LIST.selector()), ..PatchElements::new(card) }
RemoveElements::new(CARD_ITEM.at(card_id))"#;

#[derive(Element)]
#[el(section, id = "morphing", class = "mb-10 space-y-4")]
pub struct MorphingGroup {
    #[el(h2, class = "text-2xl font-semibold text-white")]
    #[default("Morphing, Preservation, Deferred Slots & SSE Patches")]
    pub heading: &'static str,
    #[el]
    #[default(ExampleCard::new(
        "data-ignore, data-ignore-morph, data-preserve-attr, Deferred, ActionOptions, PatchElements, RemoveElements",
        MorphingPlayground::new(),
        MORPHING_SOURCE,
    ))]
    pub card: ExampleCard<MorphingPlayground>,
}

pub struct MorphingDemo;

impl MorphingDemo {
    pub fn append_card(id: u32) -> PatchElements<DemoCard> {
        PatchElements {
            selector: Some(CARD_LIST.selector()),
            mode: PatchMode::Append,
            view_transition: true,
            view_transition_selector: Some(Selector::id(CARD_LIST.name)),
            ..PatchElements::new(DemoCard::new(id, format!("Card #{id} — appended via SSE")))
        }
    }

    pub async fn add_card() -> impl IntoResponse {
        let id = NEXT_CARD_ID.fetch_add(1, Ordering::Relaxed);
        Self::append_card(id)
    }

    pub async fn delete_card(
        RouteParams(DeleteCardUrl { card_id }): RouteParams<DeleteCardUrl>,
    ) -> impl IntoResponse {
        RemoveElements::new(CARD_ITEM.at(card_id))
    }

    pub async fn lazy_panel() -> impl IntoResponse {
        PatchElements {
            mode: PatchMode::Inner,
            ..PatchElements::at(
                LAZY_PANEL,
                "Loaded lazily via data-on-intersect__once when scrolled into view!",
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bluth::testing::SseTranscript;

    #[test]
    fn morphing_group_renders_ignore_preserve_deferred_and_action_options() {
        let html = MorphingGroup::new().to_string();
        assert!(html.contains("data-ignore__self"));
        assert!(html.contains("data-ignore-morph"));
        assert!(html.contains(r#"data-preserve-attr="open""#));
        assert!(html.contains(
            r#"<div id="ref-lazy-panel" data-on-intersect__once="@get('/reference/lazy')">Waiting until visible…</div>"#
        ));
        assert!(html.contains("requestCancellation: 'disabled', retry: 'never'"));
        assert!(html.contains(r#"id="ref-card-1""#));
        assert!(html.contains(r#"data-on:click="@delete('/reference/cards/1')""#));
    }

    #[test]
    fn append_card_sets_view_transition_selector() {
        let transcript: SseTranscript = MorphingDemo::append_card(7)
            .to_string()
            .parse()
            .expect("transcript");
        let patch = transcript.patches()[0];
        assert_eq!(patch.selector.as_deref(), Some("#ref-cards"));
        assert_eq!(patch.mode, PatchMode::Append);
        assert!(patch.view_transition);
        assert_eq!(patch.view_transition_selector.as_deref(), Some("#ref-cards"));
        assert!(patch.elements.contains("Card #7"));
    }
}
