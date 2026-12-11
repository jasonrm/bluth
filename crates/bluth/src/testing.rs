use std::fmt::{self, Display};
use std::str::FromStr;

use crate::Error;
use crate::datastar::{PatchMode, PatchNamespace};
use crate::html::{Html, Rendered};
use crate::signal::{SignalKey, SignalMap};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedElementsPatch {
    pub selector: Option<String>,
    pub mode: PatchMode,
    pub namespace: Option<PatchNamespace>,
    pub view_transition: bool,
    pub view_transition_selector: Option<String>,
    pub elements: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParsedSignalsPatch {
    pub only_if_missing: bool,
    pub signals: SignalMap,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SseFrame {
    Elements(ParsedElementsPatch),
    Signals(ParsedSignalsPatch),
}

#[derive(Debug, Clone, PartialEq)]
pub struct SseTranscript {
    pub frames: Vec<SseFrame>,
}

impl SseTranscript {
    pub fn patches(&self) -> Vec<&ParsedElementsPatch> {
        self.frames
            .iter()
            .filter_map(|frame| match frame {
                SseFrame::Elements(patch) => Some(patch),
                SseFrame::Signals(_) => None,
            })
            .collect()
    }

    pub fn signal_patches(&self) -> Vec<&ParsedSignalsPatch> {
        self.frames
            .iter()
            .filter_map(|frame| match frame {
                SseFrame::Signals(patch) => Some(patch),
                SseFrame::Elements(_) => None,
            })
            .collect()
    }

    pub fn signal<T>(&self, key: SignalKey<T>) -> Result<T, Error>
    where
        T: for<'de> serde::Deserialize<'de>,
    {
        for patch in self.signal_patches().into_iter().rev() {
            if patch.signals.values.contains_key(key.name) {
                return patch.signals.signal(key);
            }
        }
        Err(Error::MissingSignal(key.name))
    }
}

impl FromStr for SseTranscript {
    type Err = Error;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        let mut frames = Vec::new();
        for block in raw.split("\n\n") {
            let block = block.trim();
            if block.is_empty() {
                continue;
            }
            let mut event_name: Option<&str> = None;
            let mut data_lines: Vec<&str> = Vec::new();
            for line in block.lines() {
                if let Some(ev) = line.strip_prefix("event: ") {
                    event_name = Some(ev.trim());
                } else if let Some(data) = line.strip_prefix("data: ") {
                    data_lines.push(data);
                }
            }
            match event_name {
                Some("datastar-patch-elements") => {
                    frames.push(SseFrame::Elements(parse_elements_frame(&data_lines)?));
                }
                Some("datastar-patch-signals") => {
                    frames.push(SseFrame::Signals(parse_signals_frame(&data_lines)?));
                }
                Some(other) => {
                    return Err(Error::InvalidSse(format!("unknown SSE event `{other}`")));
                }
                None => {
                    return Err(Error::InvalidSse("missing `event:` line".to_string()));
                }
            }
        }
        Ok(Self { frames })
    }
}

fn parse_elements_frame(lines: &[&str]) -> Result<ParsedElementsPatch, Error> {
    let mut selector = None;
    let mut mode = PatchMode::Outer;
    let mut namespace = None;
    let mut view_transition = false;
    let mut view_transition_selector = None;
    let mut element_lines: Vec<&str> = Vec::new();

    for &line in lines {
        if let Some(val) = line.strip_prefix("selector ") {
            selector = Some(val.to_string());
        } else if let Some(val) = line.strip_prefix("mode ") {
            mode = match val {
                "outer" => PatchMode::Outer,
                "inner" => PatchMode::Inner,
                "replace" => PatchMode::Replace,
                "prepend" => PatchMode::Prepend,
                "append" => PatchMode::Append,
                "before" => PatchMode::Before,
                "after" => PatchMode::After,
                "remove" => PatchMode::Remove,
                other => return Err(Error::InvalidSse(format!("unknown patch mode `{other}`"))),
            };
        } else if let Some(val) = line.strip_prefix("namespace ") {
            namespace = Some(match val {
                "svg" => PatchNamespace::Svg,
                "mathml" => PatchNamespace::MathML,
                other => return Err(Error::InvalidSse(format!("unknown namespace `{other}`"))),
            });
        } else if let Some(val) = line.strip_prefix("useViewTransition ") {
            view_transition = val == "true";
        } else if let Some(val) = line.strip_prefix("viewTransitionSelector ") {
            view_transition_selector = Some(val.to_string());
        } else if let Some(val) = line.strip_prefix("elements ") {
            element_lines.push(val);
        }
    }

    Ok(ParsedElementsPatch {
        selector,
        mode,
        namespace,
        view_transition,
        view_transition_selector,
        elements: element_lines.join("\n"),
    })
}

fn parse_signals_frame(lines: &[&str]) -> Result<ParsedSignalsPatch, Error> {
    let mut only_if_missing = false;
    let mut json_lines: Vec<&str> = Vec::new();

    for &line in lines {
        if let Some(val) = line.strip_prefix("onlyIfMissing ") {
            only_if_missing = val == "true";
        } else if let Some(val) = line.strip_prefix("signals ") {
            json_lines.push(val);
        }
    }

    let signals = json_lines.join("\n").parse()?;
    Ok(ParsedSignalsPatch {
        only_if_missing,
        signals,
    })
}

const VOID_TAGS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

const RAW_TAGS: &[&str] = &["pre", "code", "textarea", "script", "style"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pretty<T>(pub T);

impl<T: Html> Display for Pretty<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let raw = Rendered(&self.0).string();
        let mut depth: usize = 0;
        let mut raw_depth: usize = 0;
        let mut first = true;
        let mut rest = raw.as_str();

        while !rest.is_empty() {
            if raw_depth > 0 {
                if let Some(lt) = rest.find("</") {
                    if lt > 0 {
                        f.write_str(&rest[..lt])?;
                    }
                    let after = &rest[lt..];
                    if let Some(gt) = after.find('>') {
                        let tag = &after[..=gt];
                        let name = tag_name(&tag[2..tag.len() - 1]);
                        f.write_str(tag)?;
                        if RAW_TAGS.contains(&name) {
                            raw_depth -= 1;
                            depth = depth.saturating_sub(1);
                        }
                        rest = &after[gt + 1..];
                    } else {
                        f.write_str(after)?;
                        break;
                    }
                } else {
                    f.write_str(rest)?;
                    break;
                }
                continue;
            }

            if rest.starts_with('<') {
                if let Some(gt) = rest.find('>') {
                    let token = &rest[..=gt];
                    rest = &rest[gt + 1..];
                    if token.starts_with("<!") {
                        write_indent(f, depth, &mut first)?;
                        f.write_str(token)?;
                    } else if token.starts_with("</") {
                        depth = depth.saturating_sub(1);
                        write_indent(f, depth, &mut first)?;
                        f.write_str(token)?;
                    } else {
                        let name = tag_name(&token[1..token.len() - 1]);
                        let self_closing =
                            token.ends_with("/>") || VOID_TAGS.contains(&name);
                        write_indent(f, depth, &mut first)?;
                        f.write_str(token)?;
                        if !self_closing {
                            depth += 1;
                            if RAW_TAGS.contains(&name) {
                                raw_depth += 1;
                            }
                        }
                    }
                } else {
                    f.write_str(rest)?;
                    break;
                }
            } else {
                let end = rest.find('<').unwrap_or(rest.len());
                let text = &rest[..end];
                rest = &rest[end..];
                if !text.is_empty() {
                    write_indent(f, depth, &mut first)?;
                    f.write_str(text)?;
                }
            }
        }
        Ok(())
    }
}

fn tag_name(inner: &str) -> &str {
    inner
        .split(|c: char| c.is_ascii_whitespace() || c == '/')
        .next()
        .unwrap_or("")
}

fn write_indent(f: &mut fmt::Formatter<'_>, depth: usize, first: &mut bool) -> fmt::Result {
    if !*first {
        f.write_str("\n")?;
    }
    *first = false;
    for _ in 0..depth {
        f.write_str("  ")?;
    }
    Ok(())
}

#[cfg(feature = "axum")]
pub struct DatastarGet<R>(pub R);

#[cfg(feature = "axum")]
impl<R: crate::route::Route> DatastarGet<R> {
    pub fn request(&self) -> Result<axum::extract::Request, Error> {
        axum::extract::Request::builder()
            .method(axum::http::Method::GET)
            .uri(self.0.path())
            .header("Datastar-Request", "true")
            .body(axum::body::Body::empty())
            .map_err(|err| Error::Body(err.to_string()))
    }
}

#[cfg(feature = "axum")]
pub struct DatastarGetSignals<R, S> {
    pub route: R,
    pub signals: S,
}

#[cfg(feature = "axum")]
impl<R: crate::route::Route, S: crate::signal::Signals> DatastarGetSignals<R, S> {
    pub fn request(&self) -> Result<axum::extract::Request, Error> {
        let json = crate::signal::SignalJsonRef(&self.signals).to_string();
        let encoded = urlencoding::encode(&json);
        let path = self.route.path();
        let sep = if path.contains('?') { '&' } else { '?' };
        let uri = format!("{path}{sep}datastar={encoded}");
        axum::extract::Request::builder()
            .method(axum::http::Method::GET)
            .uri(uri)
            .header("Datastar-Request", "true")
            .body(axum::body::Body::empty())
            .map_err(|err| Error::Body(err.to_string()))
    }
}

#[cfg(feature = "axum")]
pub struct DatastarPost<R, S> {
    pub route: R,
    pub signals: S,
}

#[cfg(feature = "axum")]
impl<R: crate::route::Route, S: crate::signal::Signals> DatastarPost<R, S> {
    pub fn request(&self) -> Result<axum::extract::Request, Error> {
        let json = crate::signal::SignalJsonRef(&self.signals).to_string();
        axum::extract::Request::builder()
            .method(axum::http::Method::POST)
            .uri(self.route.path())
            .header(axum::http::header::CONTENT_TYPE, "application/json")
            .header("Datastar-Request", "true")
            .body(axum::body::Body::from(json))
            .map_err(|err| Error::Body(err.to_string()))
    }
}

#[cfg(feature = "axum")]
pub struct SseBody {
    stream: std::pin::Pin<Box<axum::body::BodyDataStream>>,
    buffered: Vec<u8>,
}

#[cfg(feature = "axum")]
impl SseBody {
    pub fn new(body: axum::body::Body) -> Self {
        Self {
            stream: Box::pin(body.into_data_stream()),
            buffered: Vec::new(),
        }
    }

    pub fn from_response(response: axum::response::Response) -> Result<Self, Error> {
        if response.status() != axum::http::StatusCode::OK {
            return Err(Error::InvalidSse(format!(
                "expected 200 OK SSE response, got {}",
                response.status()
            )));
        }
        let content_type = response
            .headers()
            .get(axum::http::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if !content_type.contains("text/event-stream") {
            return Err(Error::InvalidSse(format!(
                "expected text/event-stream content-type, got `{content_type}`"
            )));
        }
        Ok(Self::new(response.into_body()))
    }

    pub async fn next_frame(&mut self) -> Result<Option<SseFrame>, Error> {
        use futures_core::Stream;

        loop {
            if let Some(end) = self.buffered.windows(2).position(|w| w == b"\n\n") {
                let raw_bytes: Vec<u8> = self.buffered.drain(..end + 2).collect();
                let raw = String::from_utf8(raw_bytes)
                    .map_err(|err| Error::InvalidSse(err.to_string()))?;
                let mut transcript: SseTranscript = raw.parse()?;
                if let Some(frame) = transcript.frames.pop() {
                    return Ok(Some(frame));
                }
                continue;
            }
            let chunk = std::future::poll_fn(|cx| self.stream.as_mut().poll_next(cx)).await;
            match chunk {
                Some(Ok(bytes)) => self.buffered.extend_from_slice(&bytes),
                Some(Err(err)) => return Err(Error::Body(err.to_string())),
                None => {
                    if self.buffered.iter().all(|b| b.is_ascii_whitespace()) {
                        return Ok(None);
                    }
                    let raw = String::from_utf8(std::mem::take(&mut self.buffered))
                        .map_err(|err| Error::InvalidSse(err.to_string()))?;
                    let mut transcript: SseTranscript = raw.parse()?;
                    return Ok(transcript.frames.pop());
                }
            }
        }
    }
}
