use bluth::{AttrValue, ClassTokens, Element, Html};

use crate::button::{TextLink, TextLinkSize, TextLinkStyle};

#[derive(Element)]
#[el(
    div,
    class = "flex flex-wrap items-start justify-between gap-4 pb-5 bui-border-b"
)]
pub struct PageHeader<A: Html = ()> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub heading: PageHeading,
    #[el(div, class = "flex flex-wrap items-center gap-2")]
    pub actions: A,
}

#[derive(Element)]
#[el(div, class = "flex flex-col gap-1 min-w-0")]
pub struct PageHeading {
    #[el(h1, class = "m-0 text-[1.25rem] font-semibold tracking-[-0.02em]")]
    pub title: String,
    #[el(p, class = "m-0 text-bui-sm text-bui-muted")]
    #[default(None)]
    pub description: Option<String>,
}

#[derive(Element)]
#[el(
    nav,
    class = "flex flex-wrap items-center gap-1 rounded-bui-md bg-bui-surface border \
    border-solid border-bui p-1"
)]
pub struct TabBar<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub items: C,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class(
    "inline-flex items-center gap-1.5 rounded-bui-sm py-1.5 px-3 text-bui-xs font-medium \
    no-underline whitespace-nowrap bui-color-transition hover:[color:var(--bui-fg)] \
    hover:[background:var(--bui-surface-muted)]"
)]
pub struct TabLinkStyle {
    #[class(true = "bg-bui-secondary text-bui-fg", false = "text-bui-muted")]
    pub active: bool,
}

#[derive(Element)]
#[el(a)]
pub struct TabLink<H: AttrValue, C: Html = &'static str> {
    #[attr(href)]
    pub href: H,
    #[attr(class)]
    #[default]
    pub style: TabLinkStyle,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub label: C,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class(
    "flex items-center justify-between gap-2 rounded-bui-sm py-1.5 px-2.5 text-bui-sm \
    font-medium no-underline bui-color-transition hover:[background:var(--bui-surface)] \
    hover:[color:var(--bui-fg)]"
)]
pub struct SidebarLinkStyle {
    #[class(true = "bg-bui-secondary text-bui-fg", false = "text-bui-muted")]
    pub active: bool,
}

#[derive(Element)]
#[el(a)]
pub struct SidebarLink<H: AttrValue, C: Html = &'static str> {
    #[attr(href)]
    pub href: H,
    #[attr(class)]
    #[default]
    pub style: SidebarLinkStyle,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(span)]
    pub label: C,
}

#[derive(Element)]
#[el(div, class = "flex flex-col gap-1")]
pub struct SidebarGroup<C: Html> {
    #[el(
        div,
        class = "pt-3 px-2.5 pb-1 text-bui-xxs font-semibold uppercase tracking-[0.06em] \
        text-bui-subtle"
    )]
    pub heading: &'static str,
    #[el(div, class = "flex flex-col gap-0.5")]
    pub items: C,
}

#[derive(Element)]
#[el(
    div,
    class = "flex flex-col gap-1 rounded-bui-md border border-solid border-bui \
    bg-bui-surface py-3 px-4"
)]
pub struct StatCard {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(span, class = "text-bui-xs font-medium text-bui-muted")]
    pub label: String,
    #[el(
        span,
        class = "text-[1.125rem] font-semibold font-bui-mono tracking-[-0.02em]"
    )]
    pub value: String,
    #[el(span, class = "text-bui-xs text-bui-subtle")]
    #[default(None)]
    pub detail: Option<String>,
}

#[derive(Element)]
#[el(
    div,
    class = "flex flex-col items-center justify-center text-center gap-2 py-12 px-4 \
    rounded-bui-lg border border-dashed border-bui bg-bui-surface-muted"
)]
pub struct EmptyState<A: Html = ()> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(p, class = "m-0 text-bui-sm font-medium")]
    pub title: String,
    #[el(p, class = "m-0 text-bui-xs text-bui-subtle max-w-[28rem]")]
    pub description: String,
    #[el(div, class = "mt-2 flex flex-wrap items-center justify-center gap-2")]
    pub actions: A,
}

#[derive(Element)]
#[el(
    div,
    class = "flex flex-col items-center justify-center gap-2 py-10 px-4 text-bui-xs text-bui-subtle"
)]
pub struct LoadingState {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(
        span,
        class = "inline-block w-2 h-2 rounded-full bg-bui-subtle bui-pulse"
    )]
    #[default(())]
    pub dot: (),
    #[el(span)]
    pub label: String,
}

#[derive(Element)]
pub struct PagerLinks<H: AttrValue = String> {
    #[el]
    pub first: Option<TextLink<H, &'static str>>,
    #[el]
    pub prev: Option<TextLink<H, &'static str>>,
}

#[derive(Element)]
#[el(
    div,
    class = "flex flex-wrap items-center justify-between gap-3 pt-2 text-bui-xs text-bui-muted"
)]
pub struct CursorPager<H: AttrValue = String> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(div, class = "flex items-center gap-3")]
    pub left: PagerLinks<H>,
    #[el(span, class = "font-bui-mono text-bui-subtle")]
    pub summary: String,
    #[el(div, class = "flex items-center gap-3")]
    pub right: Option<TextLink<H, &'static str>>,
}

impl<H: AttrValue> CursorPager<H> {
    pub fn links(
        first_href: Option<H>,
        prev_href: Option<H>,
        next_href: Option<H>,
        summary: impl Into<String>,
    ) -> Self {
        let style = TextLinkStyle {
            size: TextLinkSize::Sm,
        };
        Self {
            class: "",
            left: PagerLinks {
                first: first_href.map(|href| TextLink {
                    style,
                    ..TextLink::new(href, "« First")
                }),
                prev: prev_href.map(|href| TextLink {
                    style,
                    ..TextLink::new(href, "← Previous")
                }),
            },
            summary: summary.into(),
            right: next_href.map(|href| TextLink {
                style,
                ..TextLink::new(href, "Next →")
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Element)]
#[el(hr, class = "[border:0] bui-border-t my-2 mx-0")]
pub struct Separator;
