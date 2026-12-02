pub mod api;
pub mod dom;
pub mod events;
pub mod morphing;
pub mod signals;

use axum::Router;
use axum::response::IntoResponse;
use bluth::{Element, Endpoint, Route, View};

use crate::layout::{AppLayout, CodeBlock, SiteNav};

use api::ReferenceTables;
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
                class: "bg-gray-950 rounded p-3 overflow-x-auto text-sm",
                source,
            },
        }
    }
}

#[derive(Element)]
#[el(nav, class = "mb-8 flex flex-wrap gap-3 text-sm text-gray-400")]
pub struct ReferenceJumpNav {
    #[el(a, href = "#attributes", class = "underline hover:text-white")]
    #[default("Datastar Attributes")]
    attributes: &'static str,
    #[el(a, href = "#actions", class = "underline hover:text-white")]
    #[default("Actions & Expressions")]
    actions: &'static str,
    #[el(a, href = "#sse", class = "underline hover:text-white")]
    #[default("SSE & Streaming")]
    sse: &'static str,
    #[el(a, href = "#core", class = "underline hover:text-white")]
    #[default("Bluth Core & Testing")]
    core: &'static str,
    #[el(a, href = "#signals", class = "underline hover:text-white")]
    #[default("Live: Signals")]
    signals: &'static str,
    #[el(a, href = "#dom", class = "underline hover:text-white")]
    #[default("Live: DOM")]
    dom: &'static str,
    #[el(a, href = "#events", class = "underline hover:text-white")]
    #[default("Live: Events")]
    events: &'static str,
    #[el(a, href = "#morphing", class = "underline hover:text-white")]
    #[default("Live: Morphing")]
    morphing: &'static str,
}

#[derive(Element)]
#[el(div, class = "max-w-6xl mx-auto")]
pub struct ReferencePage {
    #[el]
    #[default(SiteNav::new())]
    pub nav: SiteNav,
    #[el(h1, class = "text-4xl font-bold text-white mb-2")]
    #[default("API Reference")]
    pub heading: &'static str,
    #[el(p, class = "text-gray-400 mb-6 leading-relaxed max-w-3xl")]
    #[default("Complete reference for Bluth's typed HTML/SVG macros, routes, Axum extractors, testing utilities, and all 21 open-source Datastar attributes, actions, expressions, and SSE streams — followed by live interactive playgrounds.")]
    pub intro: &'static str,
    #[el]
    #[default(ReferenceJumpNav::new())]
    pub jump: ReferenceJumpNav,
    #[el]
    #[default(ReferenceTables::build())]
    pub tables: ReferenceTables,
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
        view.page("bluth — API Reference", ReferencePage::new())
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
