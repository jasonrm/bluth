use bluth::{AttrValue, Element, Html};

use crate::button::TextLink;

#[derive(Element)]
#[el(
    div,
    class = "flex flex-wrap items-start justify-between gap-4 pb-5 bui-border-b"
)]
pub struct PageHeader<A: Html = (), H: Html = PageHeading> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub heading: H,
    #[el(div, class = "flex flex-wrap items-center gap-2")]
    pub actions: A,
}

#[derive(Element)]
#[el(div, class = "flex flex-col gap-1 min-w-0")]
pub struct PageHeading<T: Html = &'static str, D: Html = &'static str> {
    #[el(h1, class = "m-0 text-[1.25rem] font-semibold tracking-[-0.02em]")]
    pub title: T,
    #[el(p, class = "m-0 text-bui-sm text-bui-muted")]
    #[default(None)]
    pub description: Option<D>,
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

#[derive(Element)]
#[el(a, class = "inline-flex items-center gap-1.5 rounded-bui-sm py-1.5 px-3 text-bui-xs font-medium \
    no-underline whitespace-nowrap bui-focus bui-color-transition hover:[color:var(--bui-fg)] \
    hover:[background:var(--bui-surface-muted)]", aria-current = self.active.then_some("page"))]
pub struct TabLink<H: AttrValue, C: Html = &'static str> {
    #[attr(href)]
    pub href: H,
    #[default]
    #[class(true = "bg-bui-secondary text-bui-fg", false = "text-bui-muted")]
    pub active: bool,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub label: C,
}

#[derive(Element)]
#[el(a, class = "flex items-center justify-between gap-2 rounded-bui-sm py-1.5 px-2.5 text-bui-sm \
    font-medium no-underline bui-focus bui-color-transition hover:[background:var(--bui-surface)] \
    hover:[color:var(--bui-fg)]", aria-current = self.active.then_some("page"))]
pub struct SidebarLink<H: AttrValue, C: Html = &'static str> {
    #[attr(href)]
    pub href: H,
    #[default]
    #[class(true = "bg-bui-secondary text-bui-fg", false = "text-bui-muted")]
    pub active: bool,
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
pub struct StatCard<L: Html, V: Html, D: Html = &'static str> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(span, class = "text-bui-xs font-medium text-bui-muted")]
    pub label: L,
    #[el(
        span,
        class = "text-[1.125rem] font-semibold font-bui-mono tracking-[-0.02em]"
    )]
    pub value: V,
    #[el(span, class = "text-bui-xs text-bui-subtle")]
    #[default(None)]
    pub detail: Option<D>,
}

#[derive(Element)]
#[el(
    div,
    class = "flex flex-col items-center justify-center text-center gap-2 py-10 bui-inset \
    rounded-bui-lg border border-dashed border-bui bg-bui-surface-muted"
)]
pub struct EmptyState<T: Html, D: Html, A: Html = ()> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(p, class = "m-0 text-bui-sm font-medium")]
    pub title: T,
    #[el(p, class = "m-0 text-bui-xs text-bui-subtle max-w-[28rem]")]
    pub description: D,
    #[el(
        div,
        class = "mt-2 flex flex-wrap items-center justify-center gap-2 empty:hidden"
    )]
    #[default(())]
    pub actions: A,
}

#[derive(Element)]
#[el(
    div,
    role = "status",
    class = "flex flex-col items-center justify-center text-center gap-2 py-10 bui-inset text-bui-xs text-bui-subtle"
)]
pub struct LoadingState<L: Html> {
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
    pub label: L,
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
    nav,
    aria-label = "Pagination",
    class = "flex flex-wrap items-center justify-between gap-3 pt-2 text-bui-xs text-bui-muted"
)]
pub struct CursorPager<H: AttrValue, S: Html = &'static str> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(div, class = "flex items-center gap-3")]
    pub left: PagerLinks<H>,
    #[el(span, class = "font-bui-mono text-bui-subtle")]
    pub summary: S,
    #[el(div, class = "flex items-center gap-3")]
    pub right: Option<TextLink<H, &'static str>>,
}

impl<H: AttrValue, S: Html> CursorPager<H, S> {
    pub fn links(
        first_href: Option<H>,
        prev_href: Option<H>,
        next_href: Option<H>,
        summary: S,
    ) -> Self {
        Self {
            class: "",
            left: PagerLinks {
                first: first_href.map(|href| TextLink::new(href, "« First")),
                prev: prev_href.map(|href| TextLink::new(href, "← Previous")),
            },
            summary,
            right: next_href.map(|href| TextLink::new(href, "Next →")),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Element)]
#[el(hr, class = "[border:0] bui-border-t my-2 mx-0")]
pub struct Separator;
