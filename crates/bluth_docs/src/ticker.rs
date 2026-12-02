use std::time::Duration;

use axum::response::IntoResponse;
use bluth::Route;
use bluth::datastar::{AsyncSse, PatchElements, PatchMode, SseSink, Target};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(GET "/ticker")]
pub struct TickerUrl;

pub const TICKER_TEXT: Target = Target::new("ticker-text");

pub struct Ticker;

impl Ticker {
    pub async fn stream() -> impl IntoResponse {
        let words = ["Hello", "World", "from", "Bluth"];

        AsyncSse::new(async move |sink: SseSink| {
            let mut text = String::new();

            for (index, word) in words.into_iter().enumerate() {
                if index > 0 {
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    text.push(' ');
                }
                text.push_str(word);

                sink.send(PatchElements {
                    selector: Some(TICKER_TEXT.selector()),
                    mode: PatchMode::Inner,
                    ..PatchElements::new(&text)
                })
                .await?;
            }

            Ok(())
        })
    }
}
