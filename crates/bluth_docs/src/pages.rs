use std::fmt;

use axum::response::IntoResponse;
use bluth::attr::class;
use bluth::datastar::Deferred;
use bluth::el::{div, li, span, ul};
use bluth::testing::Pretty;
use bluth::{ClassTokens, Either, Element, FromRouteParts, Html, MapOr, Raw, Route, View, each};

use crate::highlight::{HtmlCode, RustCode};
use crate::layout::{AppLayout, HtmlCodeBlock, RustCodeBlock, SiteNav};
use crate::ticker::{FlipboardFrame, TICKER_TEXT, TickerUrl};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/")]
pub struct HomeUrl;

#[derive(Debug, Clone, PartialEq, Eq, Route)]
#[route(GET "/releases/{org}/{repo}")]
pub struct ReleaseUrl {
    pub org: String,
    pub repo: String,
    #[query]
    pub tab: Option<String>,
}

#[derive(Element)]
#[el(section, class = "mb-8 p-6 bg-gray-900 rounded-lg border border-gray-800")]
pub struct TickerSection {
    #[el(h2, class = "text-xl font-semibold text-white mb-3")]
    #[default("SSE Demo")]
    pub heading: &'static str,
    #[el(div, class = "text-2xl font-mono text-green-400 min-h-10")]
    #[default(Deferred::new(TICKER_TEXT, TickerUrl, ()))]
    pub slot: Deferred<FlipboardFrame, TickerUrl, ()>,
}

// ---------------------------------------------------------------------------
// 1. #[derive(Element)] structs, field roles, defaults, class merging, escaping
// ---------------------------------------------------------------------------

#[derive(Element)]
#[el(
    div,
    id = format!("release-{}", id),
    class = "rounded border p-4 space-y-2"
)]
pub struct ReleaseCard {
    #[data]
    pub id: u32,
    #[attr(class)]
    pub tone: &'static str,
    #[el(div, class = "flex items-center justify-between gap-2")]
    pub header: ReleaseHeader,
    #[el(p, class = "text-xs text-gray-300 font-mono")]
    pub note: &'static str,
}

#[derive(Element)]
pub struct ReleaseHeader {
    #[el(span, class = "font-semibold text-white")]
    pub tag: &'static str,
    #[el(span, class = "rounded bg-gray-800 px-2 py-0.5 text-xs text-green-300")]
    #[default("verified")]
    pub badge: &'static str,
}

const STRUCT_SOURCE: &str = r#"#[derive(Element)]
#[el(div, id = format!("release-{}", id), class = "rounded border p-4 space-y-2")]
pub struct ReleaseCard {
    #[data]
    pub id: u32,
    #[attr(class)]               // merges onto base classes
    pub tone: &'static str,
    #[el(div, class = "flex items-center justify-between gap-2")]
    pub header: ReleaseHeader,   // ReleaseHeader::new("v0.5.2") via #[default]
    #[el(p, class = "text-xs text-gray-300 font-mono")]
    pub note: &'static str,      // auto-escaped by default
}"#;

// ---------------------------------------------------------------------------
// 2. #[derive(Element)] enums & exhaustive variants
// ---------------------------------------------------------------------------

#[derive(Element)]
pub enum BuildBadge {
    #[el(span, class = "rounded-full bg-green-900/70 px-2.5 py-0.5 text-xs text-green-300")]
    Passing(&'static str),
    #[el(span, class = "rounded-full bg-amber-900/70 px-2.5 py-0.5 text-xs text-amber-300")]
    Warning(&'static str),
    #[el(span, class = "rounded-full bg-rose-900/70 px-2.5 py-0.5 text-xs text-rose-300")]
    Failed(&'static str),
}

#[derive(Element)]
#[el(div, class = "flex flex-wrap gap-2")]
pub struct StatusStrip {
    #[el]
    pub badges: Vec<BuildBadge>,
}

const ENUM_SOURCE: &str = r#"#[derive(Element)]
pub enum BuildBadge {
    #[el(span, class = "rounded-full bg-green-900/70 px-2.5 py-0.5 text-xs text-green-300")]
    Passing(&'static str),
    #[el(span, class = "rounded-full bg-amber-900/70 px-2.5 py-0.5 text-xs text-amber-300")]
    Warning(&'static str),
    #[el(span, class = "rounded-full bg-rose-900/70 px-2.5 py-0.5 text-xs text-rose-300")]
    Failed(&'static str),
}"#;

// ---------------------------------------------------------------------------
// 2b. #[derive(ClassTokens)] CVA-style variants & reusable components
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum Intent {
    #[default]
    #[class("bg-green-700 text-white border-transparent")]
    Primary,
    #[class("bg-gray-800 text-gray-200 border-gray-700")]
    Secondary,
    #[class("bg-rose-700 text-white border-transparent")]
    Danger,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum ControlSize {
    #[class("px-2.5 py-1 text-xs")]
    Small,
    #[default]
    #[class("px-4 py-1.5 text-sm")]
    Medium,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class(
    "inline-flex items-center justify-center rounded border font-semibold transition-colors",
    when(intent: Intent::Primary, disabled: false) => "hover:bg-green-600",
    when(intent: Intent::Secondary, disabled: false) => "hover:bg-gray-700",
    when(intent: Intent::Danger, disabled: false) => "hover:bg-rose-600",
)]
pub struct ButtonStyle {
    pub intent: Intent,
    pub size: ControlSize,
    #[class(true = "opacity-50 cursor-not-allowed")]
    pub disabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class("inline-flex items-center rounded-full border font-medium")]
pub struct BadgeStyle {
    #[default(Intent::Secondary)]
    pub intent: Intent,
    #[default(ControlSize::Small)]
    pub size: ControlSize,
}

#[derive(Element)]
#[el(
    button,
    type = "button",
    class = "inline-flex items-center justify-center rounded border font-semibold transition-colors",
    when(intent: Intent::Primary, disabled: false) => "hover:bg-green-600",
    when(intent: Intent::Secondary, disabled: false) => "hover:bg-gray-700",
    when(intent: Intent::Danger, disabled: false) => "hover:bg-rose-600",
)]
pub struct UiButton<C = &'static str> {
    #[attr(class)]
    #[default(Intent::Primary)]
    pub intent: Intent,
    #[attr(class)]
    #[default(ControlSize::Medium)]
    pub size: ControlSize,
    #[attr(disabled)]
    #[class(true = "opacity-50 cursor-not-allowed")]
    #[default(false)]
    pub disabled: bool,
    #[el]
    pub label: C,
}

#[derive(Element)]
#[el(a)]
pub struct UiButtonLink<C = &'static str> {
    #[attr(href)]
    pub href: &'static str,
    #[attr(class)]
    #[default]
    pub style: ButtonStyle,
    #[el]
    pub label: C,
}

#[derive(Element)]
#[el(span)]
pub struct UiBadge<C = &'static str> {
    #[attr(class)]
    #[default]
    pub style: BadgeStyle,
    #[el]
    pub label: C,
}

#[derive(Element)]
#[el(div, class = "space-y-3")]
pub struct VariantsPreview {
    #[el(div, class = "flex flex-wrap gap-2")]
    pub badges: Vec<UiBadge>,
    #[el(div, class = "flex flex-wrap items-center gap-2")]
    pub actions: (UiButton, UiButton, UiButton, UiButton, UiButtonLink),
}

const VARIANTS_SOURCE: &str = r#"// 1. Define shared variant axes & reusable styles once:
#[derive(Default, Clone, Copy, ClassTokens)]
pub enum Intent {
    #[default] #[class("bg-green-700 text-white border-transparent")] Primary,
    #[class("bg-gray-800 text-gray-200 border-gray-700")] Secondary,
    #[class("bg-rose-700 text-white border-transparent")] Danger,
}

#[derive(Default, Clone, Copy, ClassTokens)]
#[class(
    "inline-flex items-center rounded border font-semibold transition-colors",
    when(intent: Intent::Primary, disabled: false) => "hover:bg-green-600",
    when(intent: Intent::Secondary, disabled: false) => "hover:bg-gray-700",
    when(intent: Intent::Danger, disabled: false) => "hover:bg-rose-600",
)]
pub struct ButtonStyle {
    pub intent: Intent,
    pub size: ControlSize,
    #[class(true = "opacity-50 cursor-not-allowed")] pub disabled: bool,
}

// 2. Reuse flat on <button>, or share ButtonStyle onto <a>:
UiButton::new("Deploy")
UiButton { intent: Intent::Secondary, size: ControlSize::Small, ..UiButton::new("Preview") }
UiButton { intent: Intent::Danger, ..UiButton::new("Delete") }
UiButton { disabled: true, ..UiButton::new("Locked") }
UiButtonLink {
    style: ButtonStyle { intent: Intent::Secondary, ..Default::default() },
    ..UiButtonLink::new("/examples", "Examples →")
}"#;

// ---------------------------------------------------------------------------
// 3. Compile-time HTML5, SVG & Datastar contracts
// ---------------------------------------------------------------------------

#[derive(Element)]
#[el(svg, viewBox = "0 0 144 36", class = "h-9 w-36")]
pub struct CheckmarkMark {
    #[el(rect, x = "2", y = "2", width = "140", height = "32", rx = "8", fill = "#14532d", stroke = "#22c55e", stroke-width = "1.5")]
    pub frame: (),
    #[el(path, d = "M24 18 L31 25 L45 11", fill = "none", stroke = "#4ade80", stroke-width = "2.5", stroke-linecap = "round", stroke-linejoin = "round")]
    pub tick: (),
    #[el(text, x = "56", y = "22", fill = "#dcfce7", class = "text-xs font-mono")]
    #[default("typed svg")]
    pub label: &'static str,
}

#[derive(Element)]
#[el(tr, class = "border-t border-gray-800")]
pub struct ContractRule {
    #[el(td, class = "py-2 pr-3 font-mono text-xs text-rose-300 align-top")]
    pub invalid: &'static str,
    #[el(td, class = "py-2 text-xs text-gray-300 align-top")]
    pub reason: &'static str,
}

#[derive(Element)]
#[el(div, class = "space-y-4")]
pub struct ContractsPreview {
    #[el(div, class = "overflow-x-auto rounded border border-gray-800 bg-gray-950/60 px-3")]
    #[el(table, class = "w-full text-left")]
    #[el(tbody)]
    pub rules: Vec<ContractRule>,
    #[el(div, class = "flex items-center")]
    #[default(CheckmarkMark::new())]
    pub mark: CheckmarkMark,
}

const SVG_SOURCE: &str = r##"#[derive(Element)]
#[el(svg, viewBox = "0 0 144 36", class = "h-9 w-36")]
pub struct CheckmarkMark {
    #[el(
        rect, x = "2", y = "2", width = "140", height = "32", rx = "8",
        fill = "#14532d", stroke = "#22c55e", stroke-width = "1.5"
    )]
    pub frame: (),
    #[el(
        path, d = "M24 18 L31 25 L45 11", fill = "none",
        stroke = "#4ade80", stroke-width = "2.5", stroke-linecap = "round"
    )]
    pub tick: (),
    #[el(text, x = "56", y = "22", fill = "#dcfce7", class = "text-xs font-mono")]
    #[default("typed svg")]
    pub label: &'static str,
}"##;

// ---------------------------------------------------------------------------
// 4. Typed #[derive(Route)] & Endpoint
// ---------------------------------------------------------------------------

#[derive(Element)]
#[el(div, class = "space-y-2 text-sm")]
pub struct RouteDemo {
    #[el(p, class = "font-mono text-xs text-gray-400")]
    pub pattern: String,
    #[el(p, class = "font-mono text-xs text-green-300 break-all")]
    pub rendered: String,
    #[el(p, class = "text-xs text-gray-300")]
    pub roundtrip: String,
}

const ROUTE_SOURCE: &str = r#"#[derive(Clone, PartialEq, Eq, Route)]
#[route(GET "/releases/{org}/{repo}")]
pub struct ReleaseUrl {
    pub org: String,
    pub repo: String,
    #[query]
    pub tab: Option<String>,
}

// Mount directly into Axum with zero router-extension traits:
Router::new().merge(Endpoint::<ReleaseUrl>::router(handler))"#;

// ---------------------------------------------------------------------------
// 5. Zero-allocation combinators & decorators
// ---------------------------------------------------------------------------

const COMBINATORS_SOURCE: &str = r#"// each(...), Option<T>, MapOr, Either<L, !>, fmt::from_fn, and Raw(...):
ul(class("list-disc pl-5 text-sm"), each(items, |name| li((), *name)))
MapOr { value: None::<&str>, fallback: "anonymous" }
Either::<_, !>::Left(span(class("text-amber-300"), "typed branch"))
span((), fmt::from_fn(move |f| write!(f, "{:.2} ms", latency)))
Raw("<!-- explicit escape hatch for trusted markup -->")"#;

// ---------------------------------------------------------------------------
// 6. View<Layout> — Document + Datastar SSE from one handler
// ---------------------------------------------------------------------------

const VIEW_SOURCE: &str = r#"// Normal browser GET -> full <!doctype html> Document.
// Datastar-Request: true -> SseEvents replacing <title> and morphing #app.
pub async fn get(view: View<AppLayout>) -> impl IntoResponse {
    view.page("bluth", Home::page())
}"#;

// ---------------------------------------------------------------------------
// Shared card & page chrome
// ---------------------------------------------------------------------------

#[derive(Element)]
#[el(article, class = "p-6 bg-gray-900 rounded-lg border border-gray-800 space-y-4")]
pub struct ShowcaseCard<T> {
    #[el(h3, class = "text-lg font-semibold text-white")]
    pub title: &'static str,
    #[el(div, class = "rounded border border-gray-800 bg-gray-950/60 p-4 text-gray-200")]
    pub live: T,
    #[el(div, class = "grid lg:grid-cols-2 gap-4")]
    pub panels: ShowcasePanels,
}

#[derive(Element)]
pub struct ShowcasePanels {
    #[el(div, class = "min-w-0 space-y-1")]
    pub rust: RustPanel,
    #[el(div, class = "min-w-0 space-y-1")]
    pub html: HtmlPanel,
}

#[derive(Element)]
pub struct RustPanel {
    #[el(p, class = "text-xs font-semibold uppercase tracking-wide text-gray-500")]
    #[default("Rust")]
    pub label: &'static str,
    #[el]
    pub code: RustCodeBlock,
}

#[derive(Element)]
pub struct HtmlPanel {
    #[el(p, class = "text-xs font-semibold uppercase tracking-wide text-gray-500")]
    #[default("Rendered HTML (Pretty)")]
    pub label: &'static str,
    #[el]
    pub code: HtmlCodeBlock,
}

fn showcase_card<T: Html>(
    title: &'static str,
    live: T,
    rust_source: &'static str,
    rendered_html: String,
) -> ShowcaseCard<T> {
    ShowcaseCard {
        title,
        live,
        panels: ShowcasePanels {
            rust: RustPanel::new(RustCodeBlock {
                class: "bg-gray-950 rounded p-4 overflow-x-auto text-xs leading-relaxed",
                source: RustCode(rust_source),
            }),
            html: HtmlPanel::new(HtmlCodeBlock {
                class: "bg-gray-950 rounded p-4 overflow-x-auto text-xs leading-relaxed",
                source: HtmlCode(rendered_html),
            }),
        },
    }
}

#[derive(Element)]
#[el(nav, class = "mb-8 flex flex-wrap gap-3 text-sm text-gray-400")]
pub struct HomeJumpNav {
    #[el(a, href = "#structs", class = "underline hover:text-white")]
    #[default("Structs & Roles")]
    pub structs: &'static str,
    #[el(a, href = "#enums", class = "underline hover:text-white")]
    #[default("Enums")]
    pub enums: &'static str,
    #[el(a, href = "#variants", class = "underline hover:text-white")]
    #[default("Variants")]
    pub variants: &'static str,
    #[el(a, href = "#contracts", class = "underline hover:text-white")]
    #[default("Contracts & SVG")]
    pub contracts: &'static str,
    #[el(a, href = "#routes", class = "underline hover:text-white")]
    #[default("Routes")]
    pub routes: &'static str,
    #[el(a, href = "#combinators", class = "underline hover:text-white")]
    #[default("Combinators")]
    pub combinators: &'static str,
    #[el(a, href = "#views", class = "underline hover:text-white")]
    #[default("View<Layout>")]
    pub views: &'static str,
}

#[derive(Element)]
#[el(section, id = "views", class = "p-6 bg-gray-900 rounded-lg border border-gray-800 space-y-3")]
pub struct ViewsSection {
    #[el(h2, class = "text-lg font-semibold text-white")]
    #[default("View<Layout>")]
    pub heading: &'static str,
    #[el]
    #[default(RustCodeBlock {
        class: "bg-gray-950 rounded p-4 overflow-x-auto text-xs leading-relaxed",
        source: RustCode(VIEW_SOURCE),
    })]
    pub code: RustCodeBlock,
}

pub struct Home;

impl Home {
    pub fn page() -> impl Html {
        let card = ReleaseCard {
            id: 51,
            tone: "border-green-800 bg-green-950/30",
            header: ReleaseHeader::new("v0.5.2"),
            note: "Auto-escaped: <script>alert(1)</script>",
        };
        let card_html = Pretty(&card).to_string();

        let strip = StatusStrip {
            badges: vec![
                BuildBadge::Passing("clippy clean"),
                BuildBadge::Passing("40 compile-fail doctests"),
                BuildBadge::Warning("1 deprecation"),
                BuildBadge::Failed("0 failures"),
            ],
        };
        let strip_html = Pretty(&strip).to_string();

        let variants_preview = VariantsPreview {
            badges: vec![
                UiBadge::new("default: secondary / small"),
                UiBadge {
                    style: BadgeStyle {
                        intent: Intent::Primary,
                        ..Default::default()
                    },
                    ..UiBadge::new("reused: primary")
                },
                UiBadge {
                    style: BadgeStyle {
                        intent: Intent::Danger,
                        ..Default::default()
                    },
                    ..UiBadge::new("reused: danger")
                },
            ],
            actions: (
                UiButton::new("Deploy"),
                UiButton {
                    intent: Intent::Secondary,
                    size: ControlSize::Small,
                    ..UiButton::new("Preview")
                },
                UiButton {
                    intent: Intent::Danger,
                    ..UiButton::new("Delete")
                },
                UiButton {
                    disabled: true,
                    ..UiButton::new("Locked")
                },
                UiButtonLink {
                    style: ButtonStyle {
                        intent: Intent::Secondary,
                        ..Default::default()
                    },
                    ..UiButtonLink::new("/examples", "Examples →")
                },
            ),
        };
        let variants_html = Pretty(&variants_preview).to_string();

        let svg_html = Pretty(CheckmarkMark::new()).to_string();
        let contracts_preview = ContractsPreview {
            rules: vec![
                ContractRule {
                    invalid: r#"#[el(dv)]"#,
                    reason: "unknown tag",
                },
                ContractRule {
                    invalid: r#"#[el(div, href = "/")]"#,
                    reason: "`href` not valid on `<div>`",
                },
                ContractRule {
                    invalid: r#"#[el(button, type = "submt")]"#,
                    reason: "invalid literal for `type`",
                },
                ContractRule {
                    invalid: r#"#[el(input)] struct Bad { #[el] x: &str }"#,
                    reason: "void element cannot have children",
                },
                ContractRule {
                    invalid: r#"#[el(button, disabled = "false")]"#,
                    reason: "boolean attribute requires `bool`",
                },
                ContractRule {
                    invalid: r#"#[el(button, data-on:click = "...")]"#,
                    reason: "raw Datastar string; use `On`, `Bind`, `ComputedKey`",
                },
            ],
            mark: CheckmarkMark::new(),
        };

        let url = ReleaseUrl {
            org: "jasonrm".to_owned(),
            repo: "bluth".to_owned(),
            tab: Some("notes & diff".to_owned()),
        };
        let parsed = ReleaseUrl::from_route_parts(
            &[("org", "jasonrm"), ("repo", "bluth")],
            "tab=notes+%26+diff",
        )
        .expect("route roundtrip");
        let route_preview = RouteDemo {
            pattern: format!("PATTERN: {}", ReleaseUrl::PATTERN),
            rendered: format!("Display / AttrValue: {url}"),
            roundtrip: format!(
                "FromRouteParts → org=\"{}\", repo=\"{}\", tab={:?}",
                parsed.org, parsed.repo, parsed.tab
            ),
        };
        let route_html = Pretty(&route_preview).to_string();

        let names = ["Html", "Attrs", "Signals", "Route"];
        let latency = 0.42_f64;
        let combinators_live = div(
            class("space-y-2 text-sm"),
            (
                ul(class("list-disc pl-5 text-gray-200"), each(names, |n| li((), *n))),
                div(
                    class("flex flex-wrap gap-3 text-xs text-gray-300"),
                    (
                        span(
                            (),
                            MapOr {
                                value: None::<&str>,
                                fallback: "fallback: anonymous",
                            },
                        ),
                        Either::<_, !>::Left(span(class("text-amber-300"), "Either::Left branch")),
                        span(
                            class("font-mono text-green-300"),
                            fmt::from_fn(move |f| write!(f, "fmt::from_fn → {latency:.2} ms")),
                        ),
                        Raw("<!-- trusted raw comment -->"),
                    ),
                ),
            ),
        );
        let combinators_html = Pretty(&combinators_live).to_string();

        (
            SiteNav::new(),
            bluth::el::h1(class("text-4xl font-bold text-white mb-6"), "bluth"),
            TickerSection::new(),
            HomeJumpNav::new(),
            div(
                class("space-y-8"),
                (
                    bluth::el::section(
                        bluth::attr::id("structs"),
                        showcase_card(
                            "#[derive(Element)] Structs, Roles & Defaults",
                            card,
                            STRUCT_SOURCE,
                            card_html,
                        ),
                    ),
                    bluth::el::section(
                        bluth::attr::id("enums"),
                        showcase_card(
                            "Enum Components",
                            strip,
                            ENUM_SOURCE,
                            strip_html,
                        ),
                    ),
                    bluth::el::section(
                        bluth::attr::id("variants"),
                        showcase_card(
                            "#[derive(ClassTokens)] Variants & Reusable Components",
                            variants_preview,
                            VARIANTS_SOURCE,
                            variants_html,
                        ),
                    ),
                    bluth::el::section(
                        bluth::attr::id("contracts"),
                        showcase_card(
                            "Compile-Time HTML5, SVG & Datastar Contracts",
                            contracts_preview,
                            SVG_SOURCE,
                            svg_html,
                        ),
                    ),
                    bluth::el::section(
                        bluth::attr::id("routes"),
                        showcase_card(
                            "#[derive(Route)] & Endpoint",
                            route_preview,
                            ROUTE_SOURCE,
                            route_html,
                        ),
                    ),
                    bluth::el::section(
                        bluth::attr::id("combinators"),
                        showcase_card(
                            "Combinators & Decorators",
                            combinators_live,
                            COMBINATORS_SOURCE,
                            combinators_html,
                        ),
                    ),
                    ViewsSection::new(),
                ),
            ),
        )
    }

    pub async fn get(view: View<AppLayout>) -> impl IntoResponse {
        view.page("bluth", Self::page())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bluth::Rendered;

    #[test]
    fn home_page_renders_ticker_live_components_pretty_html_and_contracts() {
        let html = Rendered(Home::page()).string();
        assert!(html.contains(r#"<nav class="mb-8 flex gap-4 text-gray-400">"#));
        assert!(html.contains(r#"<a href="/" class="underline hover:text-white">Home</a>"#));
        assert!(html.contains(r#"<a href="/examples" class="underline hover:text-white">Examples</a>"#));
        assert!(html.contains(r#"<a href="/reference" class="underline hover:text-white">Reference</a>"#));
        assert!(html.contains(r#"<div id="ticker-text" data-init="@get('/ticker')"></div>"#));
        assert!(html.contains(r#"id="release-51""#));
        assert!(html.contains("border-green-800 bg-green-950/30"));
        assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(html.contains("40 compile-fail doctests"));
        assert!(html.contains(r#"id="variants""#));
        assert!(html.contains("opacity-50 cursor-not-allowed"));
        assert!(html.contains("hover:bg-green-600"));
        assert!(html.contains("Examples →"));
        assert!(html.contains(r#"viewBox="0 0 144 36""#));
        assert!(html.contains("/releases/jasonrm/bluth?tab=notes%20%26%20diff"));
        assert!(html.contains("fmt::from_fn → 0.42 ms"));
        assert!(html.contains("<!-- trusted raw comment -->"));
    }
}
