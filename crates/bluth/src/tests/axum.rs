use axum::body::Body;
use axum::extract::{FromRequest, FromRequestParts, Request};
use axum::http::{Method, StatusCode, header};
use axum::response::IntoResponse;

use crate::datastar::{
    AsyncSse, BroadcastSse, PatchElements, PatchMode, PatchSignals, SseEvents, SseSink, WatchSse,
};
use crate::el::{body, html, span};
use crate::testing::{DatastarGet, DatastarGetSignals, DatastarPost, SseTranscript};
use crate::{
    BareLayout, Document, Element, Endpoint, Error, RequestKind, Route, RouteParams, Signal,
    SignalMap, Signals, View,
};

#[derive(Debug, Clone, PartialEq, Eq, Route)]
#[route(POST "/register")]
struct RegisterUrl;

#[derive(Debug, Clone, PartialEq, Eq, Route)]
#[route(GET "/search")]
struct SearchUrl;

#[derive(Debug, Clone, PartialEq, Eq, Route)]
#[route(GET "/users/{user_id}")]
struct UserUrl {
    user_id: u64,
    #[query]
    tab: Option<String>,
}

#[tokio::test]
async fn signal_extractor_post_json_and_get_query_via_testing_helpers() -> Result<(), anyhow::Error>
{
    #[derive(Debug, PartialEq, Signals)]
    struct RegisterSignals {
        user_name: String,
        user_email: String,
    }

    let request = DatastarPost {
        route: RegisterUrl,
        signals: RegisterSignals {
            user_name: "John Doe".into(),
            user_email: "john@example.com".into(),
        },
    }
    .request()?;

    let Signal(signals) = Signal::<RegisterSignals>::from_request(request, &()).await?;
    assert_eq!(
        signals,
        RegisterSignals {
            user_name: "John Doe".into(),
            user_email: "john@example.com".into(),
        }
    );

    #[derive(Debug, PartialEq, Signals)]
    struct SearchSignals {
        search_term: String,
    }

    let get_req = DatastarGetSignals {
        route: SearchUrl,
        signals: SearchSignals {
            search_term: "test query".into(),
        },
    }
    .request()?;

    let Signal(query_signals) = Signal::<SearchSignals>::from_request(get_req, &()).await?;
    assert_eq!(query_signals.search_term, "test query");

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

    let no_query = DatastarGet(SearchUrl).request()?;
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
async fn document_and_doctype_element_into_response() -> Result<(), anyhow::Error> {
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

    #[derive(Element)]
    #[el(html, doctype, lang = "en")]
    struct DirectPage {
        #[el(body)]
        text: &'static str,
    }

    let (parts, body) = DirectPage { text: "hi" }.into_response().into_parts();
    assert_eq!(parts.status, StatusCode::OK);
    assert_eq!(
        String::from_utf8(axum::body::to_bytes(body, usize::MAX).await?.to_vec())?,
        r#"<!doctype html><html lang="en"><body>hi</body></html>"#
    );

    Ok(())
}

#[tokio::test]
async fn view_and_bare_layout_switch_between_document_and_datastar_sse() -> Result<(), anyhow::Error>
{
    let full_req = Request::builder().uri("/").body(Body::empty())?;
    let (mut parts, _) = full_req.into_parts();
    let view = View::<BareLayout>::from_request_parts(&mut parts, &()).await?;
    assert_eq!(view.kind, RequestKind::Document);
    let (res_parts, res_body) = view.page("Home", span((), "hi")).into_response().into_parts();
    assert_eq!(
        res_parts
            .headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("text/html; charset=utf-8")
    );
    let html_str = String::from_utf8(axum::body::to_bytes(res_body, usize::MAX).await?.to_vec())?;
    assert!(html_str.contains("<title>Home</title>"));
    assert!(html_str.contains(r#"<main id="app"><span>hi</span></main>"#));

    let ds_req = DatastarGet(SearchUrl).request()?;
    let (mut parts, _) = ds_req.into_parts();
    let view = View::<BareLayout>::from_request_parts(&mut parts, &()).await?;
    assert_eq!(view.kind, RequestKind::Datastar);
    let (res_parts, res_body) = view.page("Home", span((), "hi")).into_response().into_parts();
    assert_eq!(
        res_parts
            .headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("text/event-stream")
    );
    let sse = String::from_utf8(axum::body::to_bytes(res_body, usize::MAX).await?.to_vec())?;
    let transcript: SseTranscript = sse.parse()?;
    let patches = transcript.patches();
    assert_eq!(patches.len(), 2);
    assert_eq!(patches[0].selector.as_deref(), Some("title"));
    assert_eq!(patches[0].mode, PatchMode::Replace);
    assert_eq!(patches[0].elements, "<title>Home</title>");
    assert_eq!(patches[1].selector.as_deref(), Some("#app"));
    assert_eq!(patches[1].mode, PatchMode::Inner);
    assert_eq!(patches[1].elements, "<span>hi</span>");

    Ok(())
}

#[tokio::test]
async fn endpoint_router_and_route_params_extraction() -> Result<(), anyhow::Error> {
    async fn show_user(RouteParams(UserUrl { user_id, tab }): RouteParams<UserUrl>) -> String {
        format!("{user_id}:{}", tab.unwrap_or_default())
    }

    let app = axum::Router::new().merge(Endpoint::<UserUrl>::router(show_user));
    let response = tower::ServiceExt::oneshot(
        app,
        Request::builder()
            .uri("/users/99?tab=posts")
            .body(Body::empty())?,
    )
    .await?;
    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await?;
    assert_eq!(String::from_utf8(body.to_vec())?, "99:posts");

    Ok(())
}

#[tokio::test]
async fn async_sse_watch_sse_and_broadcast_sse() -> Result<(), anyhow::Error> {
    #[derive(Signals)]
    struct TickSignals {
        tick: u32,
    }

    let batch = SseEvents((
        PatchSignals::new((TickSignals::TICK, 1)),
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
    let transcript: SseTranscript = batch_text.parse()?;
    assert_eq!(transcript.signal(TickSignals::TICK)?, 1);
    assert_eq!(transcript.patches()[0].elements, "<span>one</span>");

    // Heterogeneous events in one AsyncSse stream with borrowed text.
    let async_sse = AsyncSse::new(async |sink: SseSink| {
        sink.send(PatchSignals::new((TickSignals::TICK, 1))).await?;
        let text = String::from("hello");
        sink.send(PatchElements::new(span((), &text))).await?;
        Ok(())
    });
    let (parts, body) = async_sse.into_response().into_parts();
    assert_eq!(parts.status, StatusCode::OK);
    let streamed = String::from_utf8(axum::body::to_bytes(body, usize::MAX).await?.to_vec())?;
    let transcript: SseTranscript = streamed.parse()?;
    assert_eq!(transcript.signal(TickSignals::TICK)?, 1);
    assert_eq!(transcript.patches()[0].elements, "<span>hello</span>");

    // WatchSse emits initial state + updates until sender drops.
    let (tx, rx) = tokio::sync::watch::channel(1u32);
    let watch_resp = WatchSse::new(rx, |n| PatchElements::new(span((), *n))).into_response();
    tx.send(2)?;
    drop(tx);
    let watch_text =
        String::from_utf8(axum::body::to_bytes(watch_resp.into_body(), usize::MAX).await?.to_vec())?;
    assert!(watch_text.contains("<span>2</span>"));

    // BroadcastSse streams sent items until sender drops.
    let (btx, brx) = tokio::sync::broadcast::channel::<&'static str>(8);
    let bcast_resp = BroadcastSse::new(brx, |msg| PatchElements::new(span((), *msg))).into_response();
    btx.send("alpha")?;
    btx.send("beta")?;
    drop(btx);
    let bcast_text =
        String::from_utf8(axum::body::to_bytes(bcast_resp.into_body(), usize::MAX).await?.to_vec())?;
    assert!(bcast_text.contains("<span>alpha</span>"));
    assert!(bcast_text.contains("<span>beta</span>"));

    Ok(())
}

#[tokio::test]
async fn sse_body_reads_live_frames_incrementally() -> Result<(), anyhow::Error> {
    use crate::testing::{SseBody, SseFrame};

    let (tx, mut rx) = tokio::sync::mpsc::channel::<&'static str>(4);
    let response = AsyncSse::new(async move |sink: SseSink| {
        while let Some(msg) = rx.recv().await {
            sink.send(PatchElements::new(span((), msg))).await?;
        }
        Ok(())
    })
    .into_response();

    let mut stream = SseBody::from_response(response)?;

    tx.send("first").await?;
    let frame1 = stream.next_frame().await?.expect("first frame");
    match frame1 {
        SseFrame::Elements(patch) => assert_eq!(patch.elements, "<span>first</span>"),
        SseFrame::Signals(_) => panic!("expected elements patch"),
    }

    tx.send("second").await?;
    drop(tx);

    let frame2 = stream.next_frame().await?.expect("second frame");
    match frame2 {
        SseFrame::Elements(patch) => assert_eq!(patch.elements, "<span>second</span>"),
        SseFrame::Signals(_) => panic!("expected elements patch"),
    }

    assert!(stream.next_frame().await?.is_none());
    Ok(())
}

#[tokio::test]
async fn async_sse_keepalive_emits_comment_frames() -> Result<(), anyhow::Error> {
    use std::time::Duration;

    let response = AsyncSse {
        keepalive: Some(Duration::from_millis(15)),
        ..AsyncSse::new(async |sink: SseSink| {
            tokio::time::sleep(Duration::from_millis(45)).await;
            sink.send(PatchElements::new(span((), "done"))).await?;
            Ok(())
        })
    }
    .into_response();

    let raw = String::from_utf8(axum::body::to_bytes(response.into_body(), usize::MAX).await?.to_vec())?;
    assert!(raw.contains(": keepalive\n\n"));
    assert!(raw.contains("<span>done</span>"));
    Ok(())
}
