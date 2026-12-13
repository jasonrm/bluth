use std::convert::Infallible;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use bluth::datastar::Target;
use bluth::{Element, Html, Layout};

use crate::assets;
use crate::examples::ExamplesUrl;
use crate::highlight::{HtmlCode, RustCode};
use crate::pages::HomeUrl;
use crate::reference::ReferenceUrl;

#[derive(Element)]
#[el(pre)]
pub struct RustCodeBlock<S = &'static str> {
    #[attr(class)]
    pub class: &'static str,
    #[el(code, class = "language-rust text-gray-200")]
    pub source: RustCode<S>,
}

#[derive(Element)]
#[el(pre)]
pub struct HtmlCodeBlock<S = String> {
    #[attr(class)]
    pub class: &'static str,
    #[el(code, class = "language-html text-gray-200")]
    pub source: HtmlCode<S>,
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
    #[default(NavLink::new(ExamplesUrl, "Examples"))]
    pub examples: NavLink<ExamplesUrl>,
    #[el]
    #[default(NavLink::new(ReferenceUrl, "Reference"))]
    pub reference: NavLink<ReferenceUrl>,
    #[el]
    #[default(NavLink::new(crate::ui::GalleryUrl, "UI"))]
    pub ui: NavLink<crate::ui::GalleryUrl>,
}

#[derive(Element)]
#[el(html, lang = "en", class = "overflow-y-scroll")]
pub struct AppDocument<P> {
    #[el(head)]
    pub head: AppHead,
    #[el(body, class = "bg-gray-950 text-gray-100 min-h-screen")]
    #[el(main, AppLayout::TARGET, class = "max-w-screen-2xl mx-auto px-6 py-12")]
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
    #[el(
        meta,
        name = "viewport",
        content = "width=device-width,initial-scale=1"
    )]
    pub viewport: (),
    #[el(title)]
    pub title: String,
    #[el(link, rel = "stylesheet", id = "stylesheet", href = styles_url)]
    pub stylesheet: (),
    #[el(script, src = datastar_url, type = "module")]
    pub datastar: (),
}

pub struct AppLayout {
    pub datastar: bluth_assets::StaticAsset,
    pub styles: bluth_assets::StaticAsset,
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
            datastar: assets::DATASTAR,
            styles: assets::STYLES,
        })
    }
}
