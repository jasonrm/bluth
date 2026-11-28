use axum::{
    extract::{FromRequest, Request},
    http::StatusCode,
    response::{IntoResponse, Response},
};

use crate::error::Error;
use crate::signal::{SignalMap, Signals};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signal<T: Signals>(pub T);

pub struct DatastarRequest {
    parts: axum::http::request::Parts,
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
