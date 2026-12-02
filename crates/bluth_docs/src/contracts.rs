use std::collections::{BTreeMap, BTreeSet};

use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use bluth::testing::SseTranscript;
use tower::ServiceExt;

use crate::app;

const ALL_PAGES: &[&str] = &[
    "/",
    "/elements",
    "/reference",
    "/examples",
    "/examples/inline-card",
    "/examples/bulk-flags",
    "/examples/inventory-table",
    "/examples/signup-check",
    "/examples/activity-feed",
    "/examples/lazy-tabs",
    "/examples/build-pipeline",
    "/examples/svg-gauge",
    "/examples/signal-audit",
    "/examples/event-lab",
    "/examples/morph-islands",
];

#[derive(Debug)]
struct HtmlElement {
    tag: String,
    attrs: Vec<(String, Option<String>)>,
}

fn unescape_html_attr(raw: &str) -> String {
    raw.replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn parse_elements(html: &str) -> Vec<HtmlElement> {
    let bytes = html.as_bytes();
    let mut elements = Vec::new();
    let mut i = 0;
    let mut skip_until: Option<&'static str> = None;

    while i < bytes.len() {
        if let Some(end_tag) = skip_until {
            if bytes[i..].starts_with(end_tag.as_bytes()) {
                i += end_tag.len();
                skip_until = None;
            } else {
                i += 1;
            }
            continue;
        }

        if bytes[i] != b'<' {
            i += 1;
            continue;
        }

        if bytes[i..].starts_with(b"<!--") {
            if let Some(end) = html[i + 4..].find("-->") {
                i = i + 4 + end + 3;
            } else {
                break;
            }
            continue;
        }

        if i + 1 >= bytes.len() || bytes[i + 1] == b'/' || bytes[i + 1] == b'!' {
            if let Some(end) = html[i..].find('>') {
                i += end + 1;
            } else {
                break;
            }
            continue;
        }

        i += 1;
        let tag_start = i;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' && bytes[i] != b'/' {
            i += 1;
        }
        let tag = html[tag_start..i].to_ascii_lowercase();
        let mut attrs = Vec::new();

        loop {
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i >= bytes.len() || bytes[i] == b'>' {
                if i < bytes.len() {
                    i += 1;
                }
                break;
            }
            if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'>' {
                i += 2;
                break;
            }

            let name_start = i;
            while i < bytes.len()
                && !bytes[i].is_ascii_whitespace()
                && bytes[i] != b'='
                && bytes[i] != b'>'
            {
                i += 1;
            }
            let name = html[name_start..i].to_owned();
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            let value = if i < bytes.len() && bytes[i] == b'=' {
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                if i < bytes.len() && bytes[i] == b'"' {
                    i += 1;
                    let val_start = i;
                    while i < bytes.len() && bytes[i] != b'"' {
                        i += 1;
                    }
                    let val = unescape_html_attr(&html[val_start..i]);
                    if i < bytes.len() {
                        i += 1;
                    }
                    Some(val)
                } else {
                    let val_start = i;
                    while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                        i += 1;
                    }
                    Some(unescape_html_attr(&html[val_start..i]))
                }
            } else {
                None
            };
            attrs.push((name, value));
        }

        if tag == "pre" {
            skip_until = Some("</pre>");
        } else if tag == "script" {
            skip_until = Some("</script>");
        } else if tag == "style" {
            skip_until = Some("</style>");
        }

        elements.push(HtmlElement { tag, attrs });
    }

    elements
}

fn kebab_to_camel(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut upper_next = false;
    for ch in input.chars() {
        if ch == '-' {
            upper_next = true;
        } else if upper_next {
            out.push(ch.to_ascii_uppercase());
            upper_next = false;
        } else {
            out.push(ch);
        }
    }
    out
}

fn strip_modifiers(key: &str) -> &str {
    key.split("__").next().unwrap_or(key)
}

fn is_expression_attr(name: &str) -> bool {
    name == "data-text"
        || name == "data-show"
        || name == "data-effect"
        || name.starts_with("data-class:")
        || name.starts_with("data-attr:")
        || name.starts_with("data-style:")
        || name.starts_with("data-computed:")
        || name.starts_with("data-on:")
        || name.starts_with("data-on-interval")
        || name.starts_with("data-on-intersect")
        || name.starts_with("data-on-signal-patch") && !name.starts_with("data-on-signal-patch-filter")
        || name.starts_with("data-init")
}

fn is_action_attr(name: &str) -> bool {
    name.starts_with("data-on:")
        || name.starts_with("data-init")
        || name.starts_with("data-on-interval")
        || name.starts_with("data-on-intersect")
}

fn extract_signal_refs(expr: &str) -> Vec<String> {
    let bytes = expr.as_bytes();
    let mut refs = Vec::new();
    let mut i = 0;
    let mut in_single = false;
    let mut in_double = false;
    let mut in_regex = false;

    while i < bytes.len() {
        let ch = bytes[i];
        if in_single {
            if ch == b'\\' {
                i += 2;
                continue;
            }
            if ch == b'\'' {
                in_single = false;
            }
            i += 1;
            continue;
        }
        if in_double {
            if ch == b'\\' {
                i += 2;
                continue;
            }
            if ch == b'"' {
                in_double = false;
            }
            i += 1;
            continue;
        }
        if in_regex {
            if ch == b'\\' {
                i += 2;
                continue;
            }
            if ch == b'/' {
                in_regex = false;
            }
            i += 1;
            continue;
        }

        if ch == b'\'' {
            in_single = true;
            i += 1;
            continue;
        }
        if ch == b'"' {
            in_double = true;
            i += 1;
            continue;
        }
        if ch == b'/' && i + 1 < bytes.len() && bytes[i + 1] != b'/' && bytes[i + 1] != b'*' {
            // Heuristic: treat `/.../` as regex when preceded by `(` or `,` or whitespace or `:`
            let prev = if i > 0 { bytes[i - 1] } else { b'(' };
            if matches!(prev, b'(' | b',' | b':' | b' ' | b'!' | b'&' | b'|') {
                in_regex = true;
                i += 1;
                continue;
            }
        }

        if ch == b'$' {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
                end += 1;
            }
            if end > start {
                refs.push(expr[start..end].to_owned());
                i = end;
                continue;
            }
        }
        i += 1;
    }

    refs
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct BackendCall {
    method: &'static str,
    path: String,
    indicator: Option<String>,
}

fn extract_backend_calls(expr: &str, indicator: Option<&str>) -> Vec<BackendCall> {
    const VERBS: [(&str, &str); 5] = [
        ("@get('", "GET"),
        ("@post('", "POST"),
        ("@put('", "PUT"),
        ("@patch('", "PATCH"),
        ("@delete('", "DELETE"),
    ];
    let mut calls = Vec::new();
    for (prefix, method) in VERBS {
        let mut rest = expr;
        while let Some(pos) = rest.find(prefix) {
            let after = &rest[pos + prefix.len()..];
            if let Some(end) = after.find('\'') {
                let path = after[..end].to_owned();
                calls.push(BackendCall {
                    method,
                    path,
                    indicator: indicator.map(str::to_owned),
                });
                rest = &after[end + 1..];
            } else {
                break;
            }
        }
    }
    calls
}

struct PageAnalysis {
    ids: BTreeSet<String>,
    signals_json: serde_json::Map<String, serde_json::Value>,
    declared_signals: BTreeSet<String>,
    calls: BTreeSet<BackendCall>,
}

fn analyze_and_lint_html(label: &str, html: &str, extra_declared: &BTreeSet<String>) -> PageAnalysis {
    let elements = parse_elements(html);
    let mut ids = BTreeSet::new();
    let mut signals_json = serde_json::Map::new();
    let mut declared_signals = extra_declared.clone();
    let mut calls = BTreeSet::new();

    for el in &elements {
        let mut indicator_sig: Option<String> = None;
        let mut has_backend_action = false;

        for (name, value) in &el.attrs {
            if name == "data-indicator" {
                indicator_sig = value.clone();
            } else if let Some(rest) = name.strip_prefix("data-indicator:") {
                indicator_sig = Some(kebab_to_camel(strip_modifiers(rest)));
            }
        }

        for (name, value) in &el.attrs {
            if name == "id"
                && let Some(id) = value
            {
                ids.insert(id.clone());
            }

            // 1. HTML5 lowercases every attribute name and terminates attributes at `/`.
            if name.starts_with("data-") {
                assert!(
                    !name.bytes().any(|b| b.is_ascii_uppercase()),
                    "[{label}] attribute `{name}` on <{}> contains uppercase characters; HTML5 lowercases attribute names, breaking Datastar key casing",
                    el.tag
                );
                assert!(
                    !name.contains('/'),
                    "[{label}] attribute `{name}` on <{}> contains `/`; HTML5 splits attribute names at `/`, breaking Datastar plugins (e.g. Tailwind opacity modifiers in `data-class:`)",
                    el.tag
                );
            }

            if (name == "data-signals" || name.starts_with("data-signals__"))
                && let Some(json) = value
            {
                let parsed: serde_json::Value = serde_json::from_str(json).unwrap_or_else(|err| {
                    panic!("[{label}] invalid JSON in `{name}`: {err} ({json})")
                });
                if let Some(obj) = parsed.as_object() {
                    for (k, v) in obj {
                        declared_signals.insert(k.clone());
                        signals_json.insert(k.clone(), v.clone());
                    }
                }
            } else if let Some(rest) = name.strip_prefix("data-computed:") {
                declared_signals.insert(kebab_to_camel(strip_modifiers(rest)));
            } else if name == "data-bind" {
                if let Some(sig) = value {
                    declared_signals.insert(sig.clone());
                }
            } else if let Some(rest) = name.strip_prefix("data-bind:") {
                declared_signals.insert(kebab_to_camel(strip_modifiers(rest)));
            } else if name == "data-indicator" {
                if let Some(sig) = value {
                    declared_signals.insert(sig.clone());
                }
            } else if let Some(rest) = name.strip_prefix("data-indicator:") {
                declared_signals.insert(kebab_to_camel(strip_modifiers(rest)));
            } else if name == "data-ref" {
                if let Some(sig) = value {
                    declared_signals.insert(sig.clone());
                }
            } else if let Some(rest) = name.strip_prefix("data-ref:") {
                declared_signals.insert(kebab_to_camel(strip_modifiers(rest)));
            }

            if is_action_attr(name)
                && let Some(expr) = value
            {
                let found = extract_backend_calls(expr, indicator_sig.as_deref());
                if !found.is_empty() {
                    has_backend_action = true;
                    calls.extend(found);
                }
            }
        }

        // 2. Datastar `data-indicator` checks `evt.detail.el === el` strictly.
        if indicator_sig.is_some() {
            assert!(
                has_backend_action,
                "[{label}] <{}> has `data-indicator` without a backend action (@get/@post/@put/@patch/@delete) on the same element; Datastar's indicator plugin requires strict element equality (`evt.detail.el === el`)",
                el.tag
            );
        }
    }

    // 3. Every `$signal` referenced in a Datastar expression must be declared on the page.
    for el in &elements {
        for (name, value) in &el.attrs {
            if is_expression_attr(name)
                && let Some(expr) = value
            {
                for sig in extract_signal_refs(expr) {
                    assert!(
                        declared_signals.contains(&sig),
                        "[{label}] expression `{name}=\"{expr}\"` on <{}> references undeclared signal `${sig}` (declared: {declared_signals:?})",
                        el.tag
                    );
                }
            }
        }
    }

    PageAnalysis {
        ids,
        signals_json,
        declared_signals,
        calls,
    }
}

async fn get_page_html(path: &str) -> String {
    let response = app()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri(path)
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "GET {path} should return 200 OK"
    );
    let ct = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(
        ct.contains("text/html"),
        "GET {path} expected text/html, got `{ct}`"
    );
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    String::from_utf8(bytes.to_vec()).expect("utf8")
}

async fn invoke_datastar_action(
    call: &BackendCall,
    signals: &serde_json::Map<String, serde_json::Value>,
) -> SseTranscript {
    let method = Method::from_bytes(call.method.as_bytes()).expect("method");
    let json = serde_json::to_string(signals).expect("json");
    let req = if method == Method::GET || method == Method::DELETE {
        let sep = if call.path.contains('?') { '&' } else { '?' };
        let uri = format!(
            "{}{sep}datastar={}",
            call.path,
            urlencoding::encode(&json)
        );
        Request::builder()
            .method(method)
            .uri(uri)
            .header("Datastar-Request", "true")
            .body(Body::empty())
            .expect("request")
    } else {
        Request::builder()
            .method(method)
            .uri(&call.path)
            .header("Datastar-Request", "true")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json))
            .expect("request")
    };

    let response = app().oneshot(req).await.expect("response");
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "{} {} failed with status {}",
        call.method,
        call.path,
        response.status()
    );
    let ct = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(
        ct.contains("text/event-stream"),
        "{} {} expected text/event-stream, got `{ct}`",
        call.method,
        call.path
    );
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let raw = String::from_utf8(bytes.to_vec()).expect("utf8");
    raw.parse().unwrap_or_else(|err| {
        panic!(
            "{} {} returned invalid SSE transcript: {err}\n{raw}",
            call.method, call.path
        )
    })
}

fn assert_indicator_cleared_on_destructive_patch(
    context: &str,
    call: &BackendCall,
    transcript: &SseTranscript,
    declared_signals: &BTreeSet<String>,
) {
    let Some(ref indicator_sig) = call.indicator else {
        return;
    };
    let destructive = transcript.patches().iter().any(|patch| {
        matches!(
            patch.mode,
            bluth::datastar::PatchMode::Remove
                | bluth::datastar::PatchMode::Replace
                | bluth::datastar::PatchMode::Outer
        )
    });
    if !destructive {
        return;
    }

    let cleared_in_patch_signals = transcript.signal_patches().iter().any(|sp| {
        sp.signals.values.get(indicator_sig.as_str()) == Some(&serde_json::Value::Bool(false))
    });
    let cleared_in_elements = transcript.patches().iter().any(|patch| {
        let morphed = analyze_and_lint_html(context, &patch.elements, declared_signals);
        morphed.signals_json.get(indicator_sig.as_str()) == Some(&serde_json::Value::Bool(false))
    });

    assert!(
        cleared_in_patch_signals || cleared_in_elements,
        "[{context}] {} {} uses `data-indicator=\"{indicator_sig}\"` and returns a Remove/Replace/Outer patch without resetting `${indicator_sig}` to `false`; removing the initiating element prevents Datastar from clearing the indicator",
        call.method,
        call.path
    );
}

#[tokio::test]
async fn all_pages_pass_html5_datastar_lint_and_router_round_trips() {
    // Long-running delayed AsyncSse endpoints are covered by dedicated zero-delay unit tests
    // (`ticker::tests::sse_streams_flipboard_patches_ending_with_message` and
    // `examples::build_pipeline::tests::pipeline_stream_patches_all_stages_title_and_progress`).
    let delayed_streams: BTreeSet<&str> = ["/ticker", "/examples/build-pipeline/run"]
        .into_iter()
        .collect();

    let mut checked_actions = BTreeMap::new();

    for &page in ALL_PAGES {
        let html = get_page_html(page).await;
        assert!(
            html.starts_with("<!doctype html>"),
            "{page} should start with <!doctype html>"
        );
        let analysis = analyze_and_lint_html(page, &html, &BTreeSet::new());

        for call in &analysis.calls {
            if delayed_streams.contains(call.path.as_str()) {
                continue;
            }
            let transcript = invoke_datastar_action(call, &analysis.signals_json).await;
            assert_indicator_cleared_on_destructive_patch(
                page,
                call,
                &transcript,
                &analysis.declared_signals,
            );
            checked_actions.insert((call.method, call.path.clone()), true);

            for patch in transcript.patches() {
                if let Some(selector) = &patch.selector
                    && let Some(id) = selector.strip_prefix('#')
                {
                    assert!(
                        analysis.ids.contains(id),
                        "[{page}] {} {} patched selector `{selector}`, which does not exist in page DOM",
                        call.method,
                        call.path
                    );
                }
                if !patch.elements.is_empty() {
                    let morphed = analyze_and_lint_html(
                        &format!("{page} -> {} {}", call.method, call.path),
                        &patch.elements,
                        &analysis.declared_signals,
                    );
                    // Also follow any secondary actions revealed by morphed edit forms (e.g. Save/Cancel).
                    for sub_call in &morphed.calls {
                        if delayed_streams.contains(sub_call.path.as_str())
                            || checked_actions.contains_key(&(sub_call.method, sub_call.path.clone()))
                        {
                            continue;
                        }
                        let mut merged_signals = analysis.signals_json.clone();
                        merged_signals.extend(morphed.signals_json.clone());
                        let sub_transcript = invoke_datastar_action(sub_call, &merged_signals).await;
                        assert_indicator_cleared_on_destructive_patch(
                            &format!("{page} -> {} {}", call.method, call.path),
                            sub_call,
                            &sub_transcript,
                            &morphed.declared_signals,
                        );
                        checked_actions.insert((sub_call.method, sub_call.path.clone()), true);
                        for sub_patch in sub_transcript.patches() {
                            if let Some(selector) = &sub_patch.selector
                                && let Some(id) = selector.strip_prefix('#')
                            {
                                assert!(
                                    analysis.ids.contains(id) || morphed.ids.contains(id),
                                    "[{page} -> {} {}] patched selector `{selector}` missing from DOM",
                                    sub_call.method,
                                    sub_call.path
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    assert!(
        checked_actions.len() >= 15,
        "expected at least 15 distinct Datastar SSE actions verified, got {}",
        checked_actions.len()
    );
}

#[test]
#[should_panic(expected = "contains uppercase characters")]
fn linter_rejects_uppercase_datastar_attribute_key() {
    let html = r#"<div data-signals="{&quot;count&quot;:1}" data-computed:badKey="$count * 2"></div>"#;
    analyze_and_lint_html("test-upper", html, &BTreeSet::new());
}

#[test]
#[should_panic(expected = "references undeclared signal")]
fn linter_rejects_undeclared_signal_reference() {
    let html = r#"<div data-signals="{&quot;count&quot;:1}"><span data-text="$typoCount"></span></div>"#;
    analyze_and_lint_html("test-undeclared", html, &BTreeSet::new());
}

#[test]
#[should_panic(expected = "contains `/`")]
fn linter_rejects_slash_in_datastar_attribute_name() {
    let html = r#"<tr data-signals="{&quot;sel&quot;:false}" data-class:bg-gray-800/60="$sel"></tr>"#;
    analyze_and_lint_html("test-slash", html, &BTreeSet::new());
}

#[test]
#[should_panic(expected = "strict element equality")]
fn linter_rejects_indicator_without_backend_action_on_same_element() {
    let html = r#"<form data-signals="{&quot;busy&quot;:false}" data-on:submit__prevent="@post('/x')"><button data-indicator="busy">Go</button></form>"#;
    analyze_and_lint_html("test-indicator", html, &BTreeSet::new());
}
