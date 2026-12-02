mod assets;
mod catalog;
#[cfg(test)]
mod contracts;
mod error;
mod examples;
mod layout;
mod pages;
mod reference;
mod search;
mod ticker;

use axum::Router;
use axum::routing::get;
use bluth::Endpoint;

use crate::assets::Asset;
use crate::catalog::{Catalog, CatalogTickUrl, CatalogUrl};
use crate::error::Error;
use crate::examples::Examples;
use crate::pages::{Home, HomeUrl};
use crate::reference::Reference;
use crate::search::{Search, SearchUrl};
use crate::ticker::{Ticker, TickerUrl};

pub fn app() -> Router {
    Router::new()
        .merge(Endpoint::<HomeUrl>::router(Home::get))
        .merge(Endpoint::<CatalogUrl>::router(Catalog::get))
        .merge(Endpoint::<CatalogTickUrl>::router(Catalog::tick))
        .merge(Examples::router())
        .merge(Reference::router())
        .merge(Endpoint::<SearchUrl>::router(Search::post))
        .route("/assets/{name}", get(Asset::get))
        .merge(Endpoint::<TickerUrl>::router(Ticker::stream))
}

async fn run() -> Result<(), Error> {
    let router = app();
    if let Ok(addr) = std::env::var("BLUTH_DOCS_ADDR") {
        let listener = tokio::net::TcpListener::bind(&addr)
            .await
            .map_err(Error::Io)?;
        axum::serve(listener, router).await.map_err(Error::Io)
    } else {
        lambda_http::run_with_streaming_response(router)
            .await
            .map_err(Error::Lambda)
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    match run().await {
        Ok(()) => Ok(()),
        Err(Error::Lambda(err)) => Err(err),
        Err(Error::Io(err)) => Err(err.into()),
    }
}
