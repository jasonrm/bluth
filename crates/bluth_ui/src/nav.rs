use bluth::{AttrValue, ClassTokens, Element, Html};

use crate::button::{TextLink, TextLinkSize, TextLinkStyle};

#[derive(Element)]
#[el(div, class = "bui-page-header")]
pub struct PageHeader<A: Html = ()> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub heading: PageHeading,
    #[el(div, class = "bui-page-actions")]
    pub actions: A,
}

#[derive(Element)]
#[el(div, class = "bui-page-heading")]
pub struct PageHeading {
    #[el(h1, class = "bui-page-title")]
    pub title: String,
    #[el(p, class = "bui-page-description")]
    #[default(None)]
    pub description: Option<String>,
}

#[derive(Element)]
#[el(nav, class = "bui-tabs")]
pub struct TabBar<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub items: C,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class("bui-tab")]
pub struct TabLinkStyle {
    #[class(true = "bui-tab-active")]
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
#[class("bui-sidebar-link")]
pub struct SidebarLinkStyle {
    #[class(true = "bui-sidebar-link-active")]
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
#[el(div, class = "bui-sidebar-group")]
pub struct SidebarGroup<C: Html> {
    #[el(div, class = "bui-sidebar-heading")]
    pub heading: &'static str,
    #[el(div, class = "bui-sidebar-items")]
    pub items: C,
}

#[derive(Element)]
#[el(div, class = "bui-stat")]
pub struct StatCard {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(span, class = "bui-stat-label")]
    pub label: String,
    #[el(span, class = "bui-stat-value")]
    pub value: String,
    #[el(span, class = "bui-stat-detail")]
    #[default(None)]
    pub detail: Option<String>,
}

#[derive(Element)]
#[el(div, class = "bui-empty")]
pub struct EmptyState<A: Html = ()> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(p, class = "bui-empty-title")]
    pub title: String,
    #[el(p, class = "bui-empty-description")]
    pub description: String,
    #[el(div, class = "bui-empty-actions")]
    pub actions: A,
}

#[derive(Element)]
#[el(div, class = "bui-loading")]
pub struct LoadingState {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(span, class = "bui-loading-dot")]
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
#[el(div, class = "bui-pager")]
pub struct CursorPager<H: AttrValue = String> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(div, class = "bui-pager-group")]
    pub left: PagerLinks<H>,
    #[el(span, class = "bui-pager-summary")]
    pub summary: String,
    #[el(div, class = "bui-pager-group")]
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
#[el(hr, class = "bui-separator")]
pub struct Separator;
