//! Each source pane embeds the Rust module that renders its preview.
mod actions;
mod address;
mod applications;
mod autocomplete;
mod collections;
mod feedback;
mod forms;
mod foundations;
mod navigation;
mod overlays;
mod playground;
mod surfaces;

use axum::{Router, response::IntoResponse};
use bluth::datastar::{Event, On, class_when, effect, init};
use bluth::{Element, Endpoint, Html, RawExpr, Route, Signals, View, attr};
use bluth_ui::{PageHeader, PageHeading, SidebarLink, Switch, TextLink};

use crate::highlight::RustCode;
use crate::layout::{AppLayout, RustCodeBlock};
use crate::pages::HomeUrl;

#[derive(Route)]
#[route(GET "/ui/gallery")]
pub struct GalleryUrl;

#[derive(Route)]
#[route(GET "/ui/gallery/recipes/punched.rs")]
struct PunchedUrl;

async fn punched() -> &'static str {
    include_str!("gallery/playground/punched.rs")
}

#[derive(Default, Signals)]
struct GallerySignals {
    light: bool,
    roomy: bool,
    source: bool,
    chapter: String,
}

#[derive(Element)]
#[el(
    section,
    id = "gallery",
    class = "ui-example",
    effect(RawExpr("document.documentElement.dataset.theme = $light ? 'light' : 'dark'")),
    class_when("gallery-roomy", GallerySignals::ROOMY),
    class_when("gallery-source-open", GallerySignals::SOURCE)
)]
struct Gallery<C: Html> {
    #[attr(signals)]
    #[default(GallerySignals::default())]
    signals: GallerySignals,
    #[el]
    header: PageHeader<(TextLink<HomeUrl>, Switch, Switch), PageHeading>,
    #[el(div, class = "gallery-grid", init(RawExpr(Self::TRACK)),
        On {window: true, passive: true, ..On::new(Event::Custom("scroll"), RawExpr("el.track()"))},
        On {window: true, ..On::new(Event::Custom("resize"), RawExpr("el.track()"))})]
    body: C,
}

impl<C: Html> Gallery<C> {
    // A disclosure or density change can move a heading without scrolling.
    // Coalesce layout changes and viewport events into one measurement.
    const TRACK: &'static str = r#"
const sections = [...el.querySelectorAll('.gallery-example')]
const pane = el.querySelector('.gallery-code')
let pending = false
el.track = () => {
  if (pending) return
  pending = true
  requestAnimationFrame(() => {
    pending = false
    if (!el.isConnected) return
    const line = Math.min(116, Math.max(88, innerHeight * .18))
    const current = sections.findLast(section => section.getBoundingClientRect().top <= line) ?? sections[0]
    const top = pane.getBoundingClientRect().top
    if (pane.offsetHeight) pane.style.setProperty('--source-top', top + 'px')
    $chapter = current.id
  })
}
const observer = new ResizeObserver(el.track)
for (const section of sections) observer.observe(section)
observer.observe(el.parentElement)
el.track()"#;
}

#[derive(Element)]
#[el(div, class = "gallery-rail")]
struct Rail {
    #[el(nav, aria-label = "Gallery sections", effect(RawExpr(Self::CURRENT)))]
    links: Vec<SidebarLink<String>>,
    #[el(div, class = "gallery-toggle")]
    toggle: Switch,
}

impl Rail {
    const CURRENT: &'static str = r#"
for (const link of el.querySelectorAll('a')) {
  if (link.hash.slice(1) !== $chapter) {
    link.removeAttribute('aria-current')
  } else {
    link.setAttribute('aria-current', 'location')
    if (el.scrollWidth > el.clientWidth) el.scrollLeft = link.offsetLeft - (el.clientWidth - link.offsetWidth) / 2
    if (el.scrollHeight > el.clientHeight) el.scrollTop = link.offsetTop - (el.clientHeight - link.offsetHeight) / 2
  }
}"#;
}

#[derive(Element)]
#[el(aside, class = "gallery-code", aria-label = "Rust source", effect(RawExpr(Self::FOLLOW)))]
struct Sources(Vec<Listing>);

impl Sources {
    const FOLLOW: &'static str = r#"
const chapter = $chapter
for (const file of el.children) file.hidden = file.id !== 'rust-' + chapter"#;
}

#[derive(Element)]
#[el(div, class = "gallery-file", hidden = true)]
struct Listing {
    #[attr(id)]
    id: String,
    #[el(header)]
    header: FileHeader,
    #[el]
    code: RustCodeBlock,
}

#[derive(Element)]
struct FileHeader {
    #[el(h2)]
    filename: String,
    #[el]
    recipe: Option<TextLink<PunchedUrl, &'static str, attr::Attr<&'static str>>>,
}

#[derive(Element)]
#[el(div, class = "gallery-examples")]
struct Sections<'a>(&'a [Example<'a>]);

#[derive(Element)]
#[el(section, tabindex = "-1", class = "gallery-example")]
struct Example<'a> {
    #[attr(id)]
    id: &'static str,
    #[el(h2, class = "m-0 text-lg font-semibold tracking-tight")]
    title: &'static str,
    #[el(p, class = "m-0 text-bui-sm text-bui-muted")]
    description: &'static str,
    #[el(div, class = "min-w-0 flex flex-col gap-4")]
    preview: &'a dyn Html,
    #[data]
    _source: &'static str,
}

#[derive(Element)]
#[el(div, class = "flex flex-wrap items-center gap-3")]
struct Line<C: Html>(C);

async fn page(view: View<AppLayout>) -> impl IntoResponse {
    let header = PageHeader::new(
        PageHeading {
            description: Some("Explore live components alongside their Rust source."),
            ..PageHeading::new("Bluth UI gallery")
        },
        (
            TextLink::new(HomeUrl, "Docs"),
            Switch::new(GallerySignals::LIGHT, "Light mode"),
            Switch::new(GallerySignals::ROOMY, "Roomy controls"),
        ),
    );
    let examples = [
        Example {
            id: "foundations",
            title: "Foundations",
            description: "Switch themes to compare surfaces and accents. Try roomy controls to change button and field heights together.",
            preview: &foundations::preview(),
            _source: include_str!("gallery/foundations.rs"),
        },
        Example {
            id: "playground",
            title: "Playground",
            description: "Format a note, choose what to include, then approve it. Hover or focus the tools for hints.",
            preview: &playground::preview(),
            _source: include_str!("gallery/playground.rs"),
        },
        Example {
            id: "actions",
            title: "Actions",
            description: "Change the draft status or archive it. Variants style the button; the action changes the signal.",
            preview: &actions::preview(),
            _source: include_str!("gallery/actions.rs"),
        },
        Example {
            id: "forms",
            title: "Forms",
            description: "Change a field and watch the summary update. The slider and number input share one value.",
            preview: &forms::preview(),
            _source: include_str!("gallery/forms.rs"),
        },
        Example {
            id: "address",
            title: "Mailing address",
            description: "Resize the window to see how the fields wrap. Entries stay in your browser.",
            preview: &address::preview(),
            _source: include_str!("gallery/address.rs"),
        },
        Example {
            id: "autocomplete",
            title: "Autocomplete",
            description: "Cabin classes filter locally. Airport suggestions come from the server. Use the arrow keys to browse and Enter to choose.",
            preview: &autocomplete::preview(),
            _source: include_str!("gallery/autocomplete.rs"),
        },
        Example {
            id: "surfaces",
            title: "Surfaces",
            description: "Compose a card from a header, content and a native disclosure.",
            preview: &surfaces::preview(),
            _source: include_str!("gallery/surfaces.rs"),
        },
        Example {
            id: "navigation",
            title: "Navigation",
            description: "Tab links are ordinary anchors. Jump to a section without resetting the examples.",
            preview: &navigation::preview(),
            _source: include_str!("gallery/navigation.rs"),
        },
        Example {
            id: "overlays",
            title: "Overlays",
            description: "Choose a side and width, then open the sheet. Try Alert commands and press Escape to return one layer at a time.",
            preview: &overlays::preview(),
            _source: include_str!("gallery/overlays.rs"),
        },
        Example {
            id: "feedback",
            title: "Feedback",
            description: "Simulate an export to see a pending button and a dismissible toast. Expand the loading and empty states below.",
            preview: &feedback::preview(),
            _source: include_str!("gallery/feedback.rs"),
        },
        Example {
            id: "collections",
            title: "Collections",
            description: "Select a row, then use the mixed-state heading to select the whole table.",
            preview: &collections::preview(),
            _source: include_str!("gallery/collections.rs"),
        },
        Example {
            id: "applications",
            title: "Applications",
            description: "Open a working example to explore complete request and response flows.",
            preview: &applications::preview(),
            _source: include_str!("gallery/applications.rs"),
        },
    ];
    let rail = Rail {
        links: examples
            .iter()
            .map(|e| SidebarLink::new(format!("#{}", e.id), e.title))
            .collect(),
        toggle: Switch::new(GallerySignals::SOURCE, "Rust"),
    };
    let sources = Sources(
        examples
            .iter()
            .map(|e| Listing {
                id: format!("rust-{}", e.id),
                header: FileHeader {
                    filename: format!("{}.rs", e.id),
                    recipe: (e.id == "playground").then(|| {
                        TextLink::from((
                            PunchedUrl,
                            "Download punched.rs",
                            attr::download("punched.rs"),
                        ))
                    }),
                },
                code: RustCodeBlock {
                    class: "m-0 text-xs leading-relaxed text-gray-200",
                    source: RustCode(e._source),
                },
            })
            .collect(),
    );
    let gallery = Gallery::new(header, (rail, Sections(&examples), sources));
    view.page("Component gallery · Bluth UI", gallery)
        .into_response()
}

pub(super) fn router() -> Router {
    Endpoint::<GalleryUrl>::router(page)
        .merge(Endpoint::<PunchedUrl>::router(punched))
        .merge(autocomplete::router())
        .merge(overlays::router())
        .merge(feedback::router())
}
