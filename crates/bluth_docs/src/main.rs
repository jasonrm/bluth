mod assets;
mod catalog;
mod error;
mod layout;
mod pages;
mod search;
mod ticker;

use crate::assets::Asset;
use crate::catalog::{Catalog, CatalogTickUrl, CatalogUrl};
use crate::error::Error;
use crate::pages::Home;
use crate::search::{Search, SearchUrl};
use crate::ticker::{Ticker, TickerUrl};
use axum::Router;
use axum::routing::{get, post};

async fn run() -> Result<(), Error> {
    let app = Router::new()
        .route("/", get(Home::get))
        .route(CatalogUrl::PATTERN, get(Catalog::get))
        .route(CatalogTickUrl::PATTERN, get(Catalog::tick))
        .route(SearchUrl::PATTERN, post(Search::post))
        .route("/assets/{name}", get(Asset::get))
        .route(TickerUrl::PATTERN, get(Ticker::stream));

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
