mod assets;
mod catalog;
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

async fn run() -> Result<(), Error> {
    let app = Router::new()
        .merge(Endpoint::<HomeUrl>::router(Home::get))
        .merge(Endpoint::<CatalogUrl>::router(Catalog::get))
        .merge(Endpoint::<CatalogTickUrl>::router(Catalog::tick))
        .merge(Examples::router())
        .merge(Reference::router())
        .merge(Endpoint::<SearchUrl>::router(Search::post))
        .route("/assets/{name}", get(Asset::get))
        .merge(Endpoint::<TickerUrl>::router(Ticker::stream));

    lambda_http::run_with_streaming_response(app)
        .await
        .map_err(Error::Lambda)
}

#[tokio::main]
async fn main() -> Result<(), lambda_http::Error> {
    match run().await {
        Ok(()) => Ok(()),
        Err(Error::Lambda(err)) => Err(err),
    }
}
