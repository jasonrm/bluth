use std::fmt::{self, Display};
#[cfg(feature = "axum")]
use std::marker::PhantomData;
use std::str::FromStr;

use crate::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

impl HttpMethod {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
        }
    }

    pub const fn datastar_fn(&self) -> &'static str {
        match self {
            Self::Get => "@get",
            Self::Post => "@post",
            Self::Put => "@put",
            Self::Patch => "@patch",
            Self::Delete => "@delete",
        }
    }
}

impl Display for HttpMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a Bluth route",
    label = "`{Self}` does not implement `bluth::Route`",
    note = "add `#[derive(bluth::Route)]` and `#[route(\"/...\")]` to your struct"
)]
pub trait Route: Display {
    const PATTERN: &'static str;

    fn path(&self) -> String {
        self.to_string()
    }
}

#[diagnostic::on_unimplemented(
    message = "`{Self}` does not specify an HTTP method",
    label = "`{Self}` does not implement `bluth::MethodRoute`",
    note = "declare an HTTP method in `#[route(GET \"/...\")]` (or `POST`/`PUT`/`PATCH`/`DELETE`), or wrap a method-agnostic route in `Action::Get(...)`"
)]
pub trait MethodRoute: Route {
    const METHOD: HttpMethod;
}

pub trait FromRouteParts: Sized {
    fn from_route_parts(path: &[(&str, &str)], query: &str) -> Result<Self, Error>;
}

pub fn write_encoded_segment<T: Display>(value: &T, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let raw = value.to_string();
    f.write_str(&urlencoding::encode(&raw))
}

pub struct QueryString<'a, 'b> {
    f: &'a mut fmt::Formatter<'b>,
    wrote: bool,
}

impl<'a, 'b> QueryString<'a, 'b> {
    pub fn new(f: &'a mut fmt::Formatter<'b>) -> Self {
        Self { f, wrote: false }
    }

    pub fn push<V: QueryValue>(&mut self, name: &str, value: &V) -> fmt::Result {
        value.write_query_param(name, self)
    }

    pub(crate) fn write_pair<T: Display>(&mut self, name: &str, value: &T) -> fmt::Result {
        let sep = if self.wrote { "&" } else { "?" };
        self.wrote = true;
        let raw = value.to_string();
        write!(
            self.f,
            "{sep}{}={}",
            urlencoding::encode(name),
            urlencoding::encode(&raw)
        )
    }
}

pub trait QueryValue {
    fn write_query_param(&self, name: &str, query: &mut QueryString<'_, '_>) -> fmt::Result;
}

impl<T: Display> QueryValue for T {
    fn write_query_param(&self, name: &str, query: &mut QueryString<'_, '_>) -> fmt::Result {
        query.write_pair(name, self)
    }
}

pub trait QueryField {
    fn write_query_field(&self, name: &str, query: &mut QueryString<'_, '_>) -> fmt::Result;
}

impl<T: Display> QueryField for Option<T> {
    fn write_query_field(&self, name: &str, query: &mut QueryString<'_, '_>) -> fmt::Result {
        if let Some(value) = self {
            query.write_pair(name, value)?;
        }
        Ok(())
    }
}

pub fn write_query_value<T: Display>(
    name: &str,
    value: &T,
    query: &mut QueryString<'_, '_>,
) -> fmt::Result {
    query.write_pair(name, value)
}

pub fn write_optional_query_value<T: Display>(
    name: &str,
    value: &Option<T>,
    query: &mut QueryString<'_, '_>,
) -> fmt::Result {
    if let Some(v) = value {
        query.write_pair(name, v)?;
    }
    Ok(())
}

pub fn parse_path_param<T>(path: &[(&str, &str)], name: &str) -> Result<T, Error>
where
    T: FromStr,
    T::Err: Display,
{
    let raw = path
        .iter()
        .find_map(|(k, v)| (*k == name).then_some(*v))
        .ok_or_else(|| Error::InvalidRoute(format!("missing path parameter `{name}`")))?;
    let decoded = urlencoding::decode(raw).map_err(|err| Error::Decode(err.to_string()))?;
    decoded
        .parse()
        .map_err(|err| Error::InvalidRoute(format!("invalid `{name}`: {err}")))
}

fn decode_query_component(raw: &str) -> Result<String, Error> {
    let with_spaces = raw.replace('+', " ");
    urlencoding::decode(&with_spaces)
        .map(|cow| cow.into_owned())
        .map_err(|err| Error::Decode(err.to_string()))
}

pub fn parse_query_param<T>(query: &str, name: &str) -> Result<T, Error>
where
    T: FromStr,
    T::Err: Display,
{
    let raw = find_query_param(query, name)
        .ok_or_else(|| Error::InvalidRoute(format!("missing query parameter `{name}`")))?;
    let decoded = decode_query_component(raw)?;
    decoded
        .parse()
        .map_err(|err| Error::InvalidRoute(format!("invalid `{name}`: {err}")))
}

pub fn parse_optional_query_param<T>(query: &str, name: &str) -> Result<Option<T>, Error>
where
    T: FromStr,
    T::Err: Display,
{
    let Some(raw) = find_query_param(query, name) else {
        return Ok(None);
    };
    let decoded = decode_query_component(raw)?;
    decoded
        .parse()
        .map(Some)
        .map_err(|err| Error::InvalidRoute(format!("invalid `{name}`: {err}")))
}

fn find_query_param<'a>(query: &'a str, name: &str) -> Option<&'a str> {
    if query.is_empty() {
        return None;
    }
    query.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        let decoded_key = decode_query_component(k).ok()?;
        (decoded_key == name).then_some(v)
    })
}

#[cfg(feature = "axum")]
pub struct Endpoint<R>(PhantomData<fn() -> R>);

#[cfg(feature = "axum")]
impl<R: MethodRoute> Endpoint<R> {
    pub fn method<H, T, S>(handler: H) -> axum::routing::MethodRouter<S>
    where
        H: axum::handler::Handler<T, S>,
        S: Clone + Send + Sync + 'static,
        T: 'static,
    {
        match R::METHOD {
            HttpMethod::Get => axum::routing::get(handler),
            HttpMethod::Post => axum::routing::post(handler),
            HttpMethod::Put => axum::routing::put(handler),
            HttpMethod::Patch => axum::routing::patch(handler),
            HttpMethod::Delete => axum::routing::delete(handler),
        }
    }

    pub fn router<H, T, S>(handler: H) -> axum::Router<S>
    where
        H: axum::handler::Handler<T, S>,
        S: Clone + Send + Sync + 'static,
        T: 'static,
    {
        axum::Router::new().route(R::PATTERN, Self::method(handler))
    }
}

#[cfg(feature = "axum")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteParams<T>(pub T);

#[cfg(feature = "axum")]
impl<S, T> axum::extract::FromRequestParts<S> for RouteParams<T>
where
    S: Send + Sync,
    T: FromRouteParts,
{
    type Rejection = Error;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let raw_params = axum::extract::RawPathParams::from_request_parts(parts, state)
            .await
            .map_err(|err| Error::InvalidRoute(err.to_string()))?;
        let pairs: Vec<(&str, &str)> = raw_params.iter().collect();
        let query = parts.uri.query().unwrap_or("");
        Ok(RouteParams(T::from_route_parts(&pairs, query)?))
    }
}
