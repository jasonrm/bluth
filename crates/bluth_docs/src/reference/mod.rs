pub mod dom;
pub mod events;
pub mod morphing;
pub mod signals;

use axum::Router;
use axum::response::IntoResponse;
use bluth::{Element, Endpoint, Route, View};

use crate::catalog::CodeBlock;
use crate::layout::{AppLayout, SiteNav};

use dom::{DomDemo, DomGroup, ValidateUrl};
use events::{EventsDemo, EventsGroup, HeartbeatUrl};
use morphing::{AddCardUrl, DeleteCardUrl, LazyPanelUrl, MorphingDemo, MorphingGroup};
use signals::SignalsGroup;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/reference")]
pub struct ReferenceUrl;

#[derive(Element)]
#[el(article, class = "p-6 bg-gray-900 rounded-lg space-y-4")]
pub struct ExampleCard<T> {
    #[el(h3, class = "text-sm font-mono text-green-400")]
    pub title: &'static str,
    #[el(div, class = "text-gray-200")]
    pub live: T,
    #[el]
    pub source: CodeBlock,
}

impl<T> ExampleCard<T> {
    pub fn new(title: &'static str, live: T, source: &'static str) -> Self {
        Self {
            title,
            live,
            source: CodeBlock {
                class: "bg-gray-950 rounded p-3 overflow-x-auto",
                source,
            },
        }
    }
}

#[derive(Element)]
#[el(nav, class = "mb-8 flex flex-wrap gap-3 text-sm text-gray-400")]
pub struct ReferenceJumpNav {
    #[el(a, href = "#signals", class = "underline hover:text-white")]
    #[default("Signals & Actions")]
    signals: &'static str,
    #[el(a, href = "#dom", class = "underline hover:text-white")]
    #[default("DOM & Validation")]
    dom: &'static str,
    #[el(a, href = "#events", class = "underline hover:text-white")]
    #[default("Events & Watchers")]
    events: &'static str,
    #[el(a, href = "#morphing", class = "underline hover:text-white")]
    #[default("Morphing & SSE")]
    morphing: &'static str,
}

#[derive(Element)]
pub struct ReferencePage {
    #[el]
    #[default(SiteNav::new())]
    pub nav: SiteNav,
    #[el(h1, class = "text-4xl font-bold text-white mb-2")]
    #[default("Datastar v1.0.5 Reference")]
    pub heading: &'static str,
    #[el(p, class = "text-gray-400 mb-6")]
    #[default("Live interactive examples of all 21 core Datastar attributes, frontend & backend actions, and SSE patches — built with typed Bluth structs.")]
    pub intro: &'static str,
    #[el]
    #[default(ReferenceJumpNav::new())]
    pub jump: ReferenceJumpNav,
    #[el]
    #[default(SignalsGroup::new())]
    pub signals: SignalsGroup,
    #[el]
    #[default(DomGroup::new())]
    pub dom: DomGroup,
    #[el]
    #[default(EventsGroup::new())]
    pub events: EventsGroup,
    #[el]
    #[default(MorphingGroup::new())]
    pub morphing: MorphingGroup,
}

pub struct Reference;

impl Reference {
    pub async fn get(view: View<AppLayout>) -> impl IntoResponse {
        view.page("bluth — Datastar reference", ReferencePage::new())
    }

    pub fn router() -> Router {
        Router::new()
            .merge(Endpoint::<ReferenceUrl>::router(Self::get))
            .merge(Endpoint::<ValidateUrl>::router(DomDemo::validate))
            .merge(Endpoint::<HeartbeatUrl>::router(EventsDemo::heartbeat))
            .merge(Endpoint::<AddCardUrl>::router(MorphingDemo::add_card))
            .merge(Endpoint::<DeleteCardUrl>::router(MorphingDemo::delete_card))
            .merge(Endpoint::<LazyPanelUrl>::router(MorphingDemo::lazy_panel))
    }
}
