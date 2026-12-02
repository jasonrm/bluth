use std::convert::Infallible;

use axum::{
    extract::{FromRequest, FromRequestParts, Request},
    http::{StatusCode, request::Parts},
    response::{IntoResponse, Response},
};

use crate::attr::lang;
use crate::datastar::{PatchElements, PatchMode, Selector, SseEvents, Target};
use crate::el::{Document, El, body, head, html, main, title};
use crate::error::Error;
use crate::html::Html;
use crate::signal::{SignalMap, Signals};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signal<T: Signals>(pub T);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestKind {
    Document,
    Datastar,
}

impl<S> FromRequestParts<S> for RequestKind
where
    S: Send + Sync,
{
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let is_datastar = parts
            .headers
            .get("Datastar-Request")
            .and_then(|v| v.to_str().ok())
            == Some("true");
        Ok(if is_datastar {
            Self::Datastar
        } else {
            Self::Document
        })
    }
}

pub trait Layout: Sized {
    const TARGET: Target;
    type Document<P: Html>: Html;

    fn document<P: Html>(self, title: String, body: P) -> Self::Document<P>;
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BareLayout;

impl Layout for BareLayout {
    const TARGET: Target = Target::new("app");
    type Document<P: Html> = El<
        crate::attr::Attr<&'static str>,
        (
            El<(), El<(), String>>,
            El<(), El<Target, P>>,
        ),
    >;

    fn document<P: Html>(self, page_title: String, page_body: P) -> Self::Document<P> {
        html(
            lang("en"),
            (
                head((), title((), page_title)),
                body((), main(Self::TARGET, page_body)),
            ),
        )
    }
}

impl<S> FromRequestParts<S> for BareLayout
where
    S: Send + Sync,
{
    type Rejection = Infallible;

    async fn from_request_parts(_parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct View<L> {
    pub layout: L,
    pub kind: RequestKind,
}

impl<L: Layout> View<L> {
    pub fn page<B: Html>(self, title: impl Into<String>, body: B) -> Page<L, B> {
        Page {
            layout: self.layout,
            kind: self.kind,
            title: title.into(),
            body,
        }
    }
}

impl<S, L> FromRequestParts<S> for View<L>
where
    S: Send + Sync,
    L: FromRequestParts<S>,
{
    type Rejection = L::Rejection;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Ok(kind) = RequestKind::from_request_parts(parts, state).await;
        let layout = L::from_request_parts(parts, state).await?;
        Ok(Self { layout, kind })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page<L, B> {
    pub layout: L,
    pub kind: RequestKind,
    pub title: String,
    pub body: B,
}

impl<L: Layout, B: Html> IntoResponse for Page<L, B> {
    fn into_response(self) -> Response {
        match self.kind {
            RequestKind::Document => {
                Document::new(self.layout.document(self.title, self.body)).into_response()
            }
            RequestKind::Datastar => {
                let title_patch = PatchElements {
                    selector: Some(Selector::css("title")),
                    mode: PatchMode::Replace,
                    ..PatchElements::new(title((), self.title))
                };
                let body_patch = PatchElements {
                    selector: Some(L::TARGET.selector()),
                    mode: PatchMode::Inner,
                    ..PatchElements::new(self.body)
                };
                SseEvents((title_patch, body_patch)).into_response()
            }
        }
    }
}

pub struct DatastarRequest {
    parts: Parts,
    body: axum::body::Body,
}

impl DatastarRequest {
    pub fn from_http(req: Request) -> Self {
        let (parts, body) = req.into_parts();
        Self { parts, body }
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.parts.headers.get(name).and_then(|v| v.to_str().ok())
    }

    pub fn query(&self) -> Option<&str> {
        self.parts.uri.query()
    }

    pub fn json(&self) -> bool {
        self.header("Content-Type")
            .is_some_and(|value| value.contains("application/json"))
    }

    pub fn datastar(&self) -> Result<(), Error> {
        match self.header("Datastar-Request") {
            Some("true") => Ok(()),
            _ => Err(Error::MissingDatastarHeader),
        }
    }

    pub async fn bytes(self) -> Result<axum::body::Bytes, Error> {
        axum::body::to_bytes(self.body, usize::MAX)
            .await
            .map_err(|err| Error::Body(err.to_string()))
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        let message = self.to_string();
        (StatusCode::BAD_REQUEST, message).into_response()
    }
}

impl<S, T> FromRequest<S> for Signal<T>
where
    S: Send + Sync,
    T: Signals,
{
    type Rejection = Error;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let map = SignalMap::from_request(req, state).await?;
        let value = T::from_signal_map(&map)?;
        Ok(Signal(value))
    }
}

impl<S> FromRequest<S> for SignalMap
where
    S: Send + Sync,
{
    type Rejection = Error;

    async fn from_request(req: Request, _state: &S) -> Result<Self, Self::Rejection> {
        let request = DatastarRequest::from_http(req);
        let header = request.datastar();
        let json = request.json();
        let query = request.query().unwrap_or("").to_owned();
        match header {
            Err(err) => Err(err),
            Ok(()) if json => match request.bytes().await {
                Ok(bytes) => SignalMap::from_json(&bytes),
                Err(err) => Err(err),
            },
            Ok(()) => SignalMap::from_query(&query),
        }
    }
}
