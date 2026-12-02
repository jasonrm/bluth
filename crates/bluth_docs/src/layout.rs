use std::convert::Infallible;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use bluth::datastar::Target;
use bluth::{Element, Html, Layout};

use crate::assets::Asset;
use crate::elements::ElementsUrl;
use crate::examples::ExamplesUrl;
use crate::pages::HomeUrl;
use crate::reference::ReferenceUrl;

#[derive(Element)]
#[el(pre)]
pub struct CodeBlock {
    #[attr(class)]
    pub class: &'static str,
    #[el(code, class = "text-sm text-green-400")]
    pub source: &'static str,
}

#[derive(Element)]
#[el(pre)]
pub struct OwnedCodeBlock {
    #[attr(class)]
    pub class: &'static str,
    #[el(code, class = "text-sm text-cyan-300")]
    pub source: String,
}

#[derive(Element)]
#[el(a)]
pub struct NavLink<H> {
    #[attr(href)]
    pub href: H,
    #[attr(class)]
    #[default("underline hover:text-white")]
    pub class: &'static str,
    #[el]
    pub label: &'static str,
}

#[derive(Element)]
#[el(nav, class = "mb-8 flex gap-4 text-gray-400")]
pub struct SiteNav {
    #[el]
    #[default(NavLink::new(HomeUrl, "Home"))]
    pub home: NavLink<HomeUrl>,
    #[el]
    #[default(NavLink::new(ElementsUrl, "Elements"))]
    pub elements: NavLink<ElementsUrl>,
    #[el]
    #[default(NavLink::new(ExamplesUrl, "Examples"))]
    pub examples: NavLink<ExamplesUrl>,
    #[el]
    #[default(NavLink::new(ReferenceUrl, "Reference"))]
    pub reference: NavLink<ReferenceUrl>,
}

#[derive(Element)]
#[el(html, lang = "en", class = "overflow-y-scroll")]
pub struct AppDocument<P> {
    #[el(head)]
    pub head: AppHead,
    #[el(body, class = "bg-gray-950 text-gray-100 min-h-screen")]
    #[el(main, AppLayout::TARGET, class = "max-w-3xl mx-auto px-6 py-12")]
    pub body: P,
}

#[derive(Element)]
pub struct AppHead {
    #[data]
    pub styles_url: &'static str,
    #[data]
    pub datastar_url: &'static str,
    #[el(meta, charset = "utf-8")]
    pub charset: (),
    #[el(meta, name = "viewport", content = "width=device-width,initial-scale=1")]
    pub viewport: (),
    #[el(title)]
    pub title: String,
    #[el(link, rel = "stylesheet", id = "stylesheet", href = styles_url)]
    pub stylesheet: (),
    #[el(script, src = datastar_url, type = "module")]
    pub datastar: (),
}

pub struct AppLayout {
    pub datastar: Asset,
    pub styles: Asset,
}

impl Layout for AppLayout {
    const TARGET: Target = Target::new("app");
    type Document<P: Html> = AppDocument<P>;

    fn document<P: Html>(self, title: String, body: P) -> Self::Document<P> {
        AppDocument {
            head: AppHead::new(self.styles.url, self.datastar.url, title),
            body,
        }
    }
}

impl<S> FromRequestParts<S> for AppLayout
where
    S: Send + Sync,
{
    type Rejection = Infallible;

    async fn from_request_parts(_parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self {
            datastar: Asset::datastar(),
            styles: Asset::styles(),
        })
    }
}
