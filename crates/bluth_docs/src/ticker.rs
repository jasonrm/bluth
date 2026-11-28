use axum::response::IntoResponse;
use bluth::datastar::{PatchElements, PatchMode, SseStream, Target};
use bluth::define_url;
use std::time::Duration;

define_url!(TickerUrl, "/ticker");

pub const TICKER_TEXT: Target = Target("ticker-text");

pub struct Ticker;

impl Ticker {
    pub async fn stream() -> impl IntoResponse {
        let words = ["Hello", "World", "from", "Bluth"];

        let stream = async_stream::stream! {
            let mut text = String::new();

            for (index, word) in words.into_iter().enumerate() {
                if index > 0 {
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    text.push(' ');
                }
                text.push_str(word);

                yield PatchElements {
                    selector: Some(TICKER_TEXT.selector()),
                    mode: PatchMode::Inner,
                    ..PatchElements::new(text.clone())
                };
            }
        };

        SseStream::new(stream)
    }
}
