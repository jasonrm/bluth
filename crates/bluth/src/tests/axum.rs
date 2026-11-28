use crate::datastar::{Action, PatchElements, PatchSignals, SseEvents, SseStream};
use crate::el::{body, html, span};
use crate::{Document, Error, Signal, SignalMap, Signals};
use axum::body::Body;
use axum::extract::{FromRequest, Request};
use axum::http::{Method, StatusCode, header};
use axum::response::IntoResponse;

#[tokio::test]
async fn signal_extractor_post_json_multi_field() -> Result<(), anyhow::Error> {
    #[derive(Debug, PartialEq, Signals)]
    struct RegisterSignals {
        user_name: String,
        user_email: String,
    }

    let json_body = r#"{"userName":"John Doe","userEmail":"john@example.com"}"#;
    let request = Request::builder()
        .method(Method::POST)
        .uri("/register")
        .header(header::CONTENT_TYPE, "application/json")
        .header("Datastar-Request", "true")
        .body(Body::from(json_body))?;

    let Signal(signals) = Signal::<RegisterSignals>::from_request(request, &()).await?;
    assert_eq!(
        signals,
        RegisterSignals {
            user_name: "John Doe".into(),
            user_email: "john@example.com".into(),
        }
    );

    Ok(())
}

#[tokio::test]
async fn signal_extractor_get_query() -> Result<(), anyhow::Error> {
    #[derive(Debug, PartialEq, Signals)]
    struct SearchSignals {
        search_term: String,
    }

    let query = "datastar=%7B%22searchTerm%22%3A%22test%20query%22%7D";
    let request = Request::builder()
        .method(Method::GET)
        .uri(format!("/search?{query}"))
        .header("Datastar-Request", "true")
        .body(Body::empty())?;

    let Signal(signals) = Signal::<SearchSignals>::from_request(request, &()).await?;
    assert_eq!(signals.search_term, "test query");

    Ok(())
}

#[tokio::test]
async fn signal_extractor_errors() -> Result<(), anyhow::Error> {
    #[derive(Debug, Signals)]
    struct SearchSignals {
        search_term: String,
    }

    let no_header = Request::builder()
        .method(Method::POST)
        .uri("/search")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"searchTerm":"x"}"#))?;
    assert!(matches!(
        Signal::<SearchSignals>::from_request(no_header, &()).await,
        Err(Error::MissingDatastarHeader)
    ));

    let no_query = Request::builder()
        .method(Method::GET)
        .uri("/search")
        .header("Datastar-Request", "true")
        .body(Body::empty())?;
    assert!(matches!(
        SignalMap::from_request(no_query, &()).await,
        Err(Error::MissingDatastarQuery)
    ));

    let bad_json = Request::builder()
        .method(Method::POST)
        .uri("/search")
        .header(header::CONTENT_TYPE, "application/json")
        .header("Datastar-Request", "true")
        .body(Body::from("not-json"))?;
    assert!(matches!(
        SignalMap::from_request(bad_json, &()).await,
        Err(Error::Json(_))
    ));

    let missing_signal = Request::builder()
        .method(Method::POST)
        .uri("/search")
        .header(header::CONTENT_TYPE, "application/json")
        .header("Datastar-Request", "true")
        .body(Body::from(r#"{"other":"x"}"#))?;
    assert!(matches!(
        Signal::<SearchSignals>::from_request(missing_signal, &()).await,
        Err(Error::MissingSignal("searchTerm"))
    ));

    Ok(())
}

#[tokio::test]
async fn document_into_response_sets_html_content_type() -> Result<(), anyhow::Error> {
    let doc = Document::new(html((), body((), span((), "hello"))));
    let (parts, body) = doc.into_response().into_parts();

    assert_eq!(parts.status, StatusCode::OK);
    assert_eq!(
        parts
            .headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("text/html; charset=utf-8")
    );
    let bytes = axum::body::to_bytes(body, usize::MAX).await?;
    assert_eq!(
        String::from_utf8(bytes.to_vec())?,
        "<!doctype html><html><body><span>hello</span></body></html>"
    );

    Ok(())
}

#[tokio::test]
async fn sse_events_and_stream_into_response() -> Result<(), anyhow::Error> {
    #[derive(Signals)]
    struct TickSignals {
        tick: u32,
    }

    let batch = SseEvents((
        PatchSignals::from_entries(vec![TickSignals::TICK.entry(1)?]),
        PatchElements::new(span((), "one")),
    ));
    let (parts, body) = batch.into_response().into_parts();
    assert_eq!(parts.status, StatusCode::OK);
    assert_eq!(
        parts
            .headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("text/event-stream")
    );
    let batch_text = String::from_utf8(axum::body::to_bytes(body, usize::MAX).await?.to_vec())?;
    assert!(batch_text.contains("event: datastar-patch-signals"));
    assert!(batch_text.contains("event: datastar-patch-elements"));

    let stream = async_stream::stream! {
        yield PatchElements::new(span((), "first"));
        yield PatchElements::new(span((), "second"));
    };
    let (parts, body) = SseStream::new(stream).into_response().into_parts();
    assert_eq!(parts.status, StatusCode::OK);
    assert_eq!(
        parts
            .headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("text/event-stream")
    );
    assert_eq!(
        parts
            .headers
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("no-cache")
    );
    let streamed = String::from_utf8(axum::body::to_bytes(body, usize::MAX).await?.to_vec())?;
    assert!(streamed.contains("data: elements <span>first</span>"));
    assert!(streamed.contains("data: elements <span>second</span>"));

    assert_eq!(Action::Get("/stream").to_string(), "@get('/stream')");

    Ok(())
}
