//! Each source disclosure embeds the Rust module that renders its preview.
mod actions;
mod applications;
mod collections;
mod feedback;
mod forms;
mod foundations;
mod navigation;
mod overlays;
mod surfaces;

use axum::{Router, response::IntoResponse};
use bluth::datastar::{Event, On, class_when, effect, init};
use bluth::{Element, Endpoint, Html, RawExpr, Route, Signals, View};
use bluth_ui::{Collapsible, PageHeader, PageHeading, SidebarLink, Switch, TextLink};

use crate::highlight::RustCode;
use crate::layout::{AppLayout, RustCodeBlock};
use crate::pages::HomeUrl;

#[derive(Route)]
#[route(GET "/ui/gallery")]
pub struct GalleryUrl;

#[derive(Default, Signals)]
struct Theme {
    light: bool,
    roomy: bool,
}

#[derive(Element)]
#[el(
    section,
    id = "gallery",
    class = "ui-example max-w-5xl mx-auto",
    effect(RawExpr("document.documentElement.dataset.theme = $light ? 'light' : 'dark'")),
    class_when("gallery-roomy", Theme::ROOMY)
)]
struct Gallery<C: Html> {
    #[attr(signals)]
    #[default(Theme::default())]
    theme: Theme,
    #[el]
    header: PageHeader<(TextLink<HomeUrl>, Switch, Switch), PageHeading>,
    #[el(div, class = "grid gap-8 md:grid-cols-[11rem_minmax(0,1fr)] pt-6")]
    body: C,
}

#[derive(Element)]
#[el(nav, aria-label = "Gallery sections",
    init(RawExpr(Index::LOCATION)),
    On { window: true, ..On::new(Event::Custom("hashchange"), RawExpr(Index::LOCATION)) }, class = "flex flex-wrap md:flex-col gap-1 self-start md:sticky md:top-6")]
struct Index(Vec<SidebarLink<&'static str>>);

impl Index {
    const LOCATION: &'static str = r#"
for (const link of el.querySelectorAll('a')) {
  if (link.hash === location.hash) link.setAttribute('aria-current', 'location')
  else link.removeAttribute('aria-current')
}"#;
}

#[derive(Element)]
#[el(div, class = "min-w-0 flex flex-col gap-12")]
struct Sections<C: Html>(C);

#[derive(Element)]
#[el(
    section,
    tabindex = "-1",
    class = "min-w-0 flex flex-col gap-3 scroll-mt-6"
)]
struct Example<C: Html> {
    #[attr(id)]
    id: &'static str,
    #[el(h2, class = "m-0 text-lg font-semibold tracking-tight")]
    title: &'static str,
    #[el(p, class = "m-0 text-bui-sm text-bui-muted")]
    description: &'static str,
    #[el(div, class = "min-w-0 flex flex-col gap-4")]
    preview: C,
    #[el]
    source: Collapsible<&'static str, RustCodeBlock>,
}

#[derive(Element)]
#[el(div, class = "flex flex-wrap items-center gap-3")]
struct Line<C: Html>(C);

fn source(code: &'static str) -> Collapsible<&'static str, RustCodeBlock> {
    Collapsible::new(
        "View Rust source",
        RustCodeBlock {
            class: "m-0 rounded-lg bg-gray-950 p-4 text-xs leading-relaxed overflow-x-auto",
            source: RustCode(code),
        },
    )
}

async fn page(view: View<AppLayout>) -> impl IntoResponse {
    let header = PageHeader::new(
        PageHeading {
            description: Some("Try the components and inspect the Rust behind each preview."),
            ..PageHeading::new("Bluth UI gallery")
        },
        (
            TextLink::new(HomeUrl, "Docs"),
            Switch::new(Theme::LIGHT, "Light mode"),
            Switch::new(Theme::ROOMY, "Roomy controls"),
        ),
    );
    let index = Index(
        [
            ("#foundations", "Foundations"),
            ("#actions", "Actions"),
            ("#forms", "Forms"),
            ("#surfaces", "Surfaces"),
            ("#navigation", "Navigation"),
            ("#overlays", "Overlays"),
            ("#feedback", "Feedback"),
            ("#collections", "Collections"),
            ("#applications", "Applications"),
        ]
        .into_iter()
        .map(|(href, label)| SidebarLink::new(href, label))
        .collect(),
    );
    let sections = Sections((
        Example {
            id: "foundations",
            title: "Foundations",
            description: "Switch themes to compare surfaces and accents. Try roomy controls to change button and field heights together.",
            preview: foundations::preview(),
            source: source(include_str!("gallery/foundations.rs")),
        },
        Example {
            id: "actions",
            title: "Actions",
            description: "Change the draft status or archive it. Variants style the button; the action changes the signal.",
            preview: actions::preview(),
            source: source(include_str!("gallery/actions.rs")),
        },
        Example {
            id: "forms",
            title: "Forms",
            description: "Change a field and watch the summary update. The slider and number input share one value.",
            preview: forms::preview(),
            source: source(include_str!("gallery/forms.rs")),
        },
        Example {
            id: "surfaces",
            title: "Surfaces",
            description: "Compose a card from a header, content and a native disclosure.",
            preview: surfaces::preview(),
            source: source(include_str!("gallery/surfaces.rs")),
        },
        Example {
            id: "navigation",
            title: "Navigation",
            description: "Tab links are ordinary anchors. Jump to a section without resetting the examples.",
            preview: navigation::preview(),
            source: source(include_str!("gallery/navigation.rs")),
        },
        Example {
            id: "overlays",
            title: "Overlays",
            description: "Choose a side and width, then open the sheet. Try Alert commands and press Escape to return one layer at a time.",
            preview: overlays::preview(),
            source: source(include_str!("gallery/overlays.rs")),
        },
        Example {
            id: "feedback",
            title: "Feedback",
            description: "Simulate an export to see a pending button and a dismissible toast. Expand the loading and empty states below.",
            preview: feedback::preview(),
            source: source(include_str!("gallery/feedback.rs")),
        },
        Example {
            id: "collections",
            title: "Collections",
            description: "Select a row, then use the mixed-state heading to select the whole table.",
            preview: collections::preview(),
            source: source(include_str!("gallery/collections.rs")),
        },
        Example {
            id: "applications",
            title: "Applications",
            description: "Open a working example to explore complete request and response flows.",
            preview: applications::preview(),
            source: source(include_str!("gallery/applications.rs")),
        },
    ));
    view.page(
        "Component gallery · Bluth UI",
        Gallery::new(header, (index, sections)),
    )
}

pub(super) fn router() -> Router {
    Endpoint::<GalleryUrl>::router(page)
        .merge(overlays::router())
        .merge(feedback::router())
}
