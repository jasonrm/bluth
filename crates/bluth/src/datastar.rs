#[cfg(feature = "axum")]
use axum::body::Body;
#[cfg(feature = "axum")]
use axum::http::{StatusCode, header};
#[cfg(feature = "axum")]
use axum::response::{IntoResponse, Response};
#[cfg(feature = "axum")]
use bytes::Bytes;
#[cfg(feature = "axum")]
use futures_core::Stream;
#[cfg(feature = "axum")]
use std::convert::Infallible;
use std::fmt::{self, Display, Write};
#[cfg(feature = "axum")]
use std::pin::Pin;
#[cfg(feature = "axum")]
use std::task::{Context, Poll};
use std::time::Duration;
use strum::AsRefStr;

use crate::Error;
use crate::attr::{Attr, BoolAttr, DynAttr, PrefixedName};
use crate::html::{Attrs, Either, EscapedAttr, Html, Rendered};
use crate::signal::{SignalEntry, SignalKey, SignalMap, SignalRef, Signals};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target(pub &'static str);

impl Target {
    pub fn id(&self) -> Attr<&'static str> {
        crate::attr::id(self.0)
    }

    pub fn selector(&self) -> String {
        format!("#{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action<P = String> {
    Get(P),
    Post(P),
    Put(P),
    Patch(P),
    Delete(P),
}

impl<P: Display> Display for Action<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Action::Get(path) => write!(f, "@get('{path}')"),
            Action::Post(path) => write!(f, "@post('{path}')"),
            Action::Put(path) => write!(f, "@put('{path}')"),
            Action::Patch(path) => write!(f, "@patch('{path}')"),
            Action::Delete(path) => write!(f, "@delete('{path}')"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct On<V> {
    pub event: &'static str,
    pub action: V,
    pub prevent: bool,
    pub stop: bool,
    pub once: bool,
    pub outside: bool,
    pub window: bool,
    pub document: bool,
    pub debounce: Option<Duration>,
    pub throttle: Option<Duration>,
    pub view_transition: bool,
}

impl<V> On<V> {
    pub fn new(event: &'static str, action: V) -> Self {
        Self {
            event,
            action,
            prevent: false,
            stop: false,
            once: false,
            outside: false,
            window: false,
            document: false,
            debounce: None,
            throttle: None,
            view_transition: false,
        }
    }
}

impl<V: Display> Attrs for On<V> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, " data-on:{}", self.event)?;
        if self.prevent {
            f.write_str("__prevent")?;
        }
        if self.stop {
            f.write_str("__stop")?;
        }
        if self.once {
            f.write_str("__once")?;
        }
        if self.outside {
            f.write_str("__outside")?;
        }
        if self.window {
            f.write_str("__window")?;
        }
        if self.document {
            f.write_str("__document")?;
        }
        if let Some(duration) = self.debounce {
            f.write_str("__debounce.")?;
            write_duration(f, duration)?;
        }
        if let Some(duration) = self.throttle {
            f.write_str("__throttle.")?;
            write_duration(f, duration)?;
        }
        if self.view_transition {
            f.write_str("__viewtransition")?;
        }
        write!(f, "=\"{}\"", EscapedAttr(&self.action))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnInterval {
    pub duration: Duration,
    pub leading: bool,
    pub view_transition: bool,
}

impl OnInterval {
    pub fn new(duration: Duration) -> Self {
        Self {
            duration,
            leading: false,
            view_transition: false,
        }
    }
}

impl Display for OnInterval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("data-on-interval__duration.")?;
        write_duration(f, self.duration)?;
        if self.leading {
            f.write_str(".leading")?;
        }
        if self.view_transition {
            f.write_str("__viewtransition")?;
        }
        Ok(())
    }
}

fn write_duration(f: &mut fmt::Formatter<'_>, duration: Duration) -> fmt::Result {
    let ms = duration.as_millis();
    if ms >= 1000 && ms.is_multiple_of(1000) {
        write!(f, "{}s", ms / 1000)
    } else {
        write!(f, "{ms}ms")
    }
}

pub fn signals(map: SignalMap) -> Attr<SignalMap> {
    Attr {
        name: "data-signals",
        value: map,
    }
}

pub fn signals_of<S: Signals>(state: &S) -> Result<Attr<SignalMap>, Error> {
    Ok(signals(state.signal_map()?))
}

pub fn bind<T>(key: SignalKey<T>) -> Attr<&'static str> {
    Attr {
        name: "data-bind",
        value: key.name,
    }
}

pub fn indicator<T>(key: SignalKey<T>) -> Attr<&'static str> {
    Attr {
        name: "data-indicator",
        value: key.name,
    }
}

pub fn text<T>(key: SignalKey<T>) -> Attr<SignalRef> {
    Attr {
        name: "data-text",
        value: key.reference(),
    }
}

pub fn text_expr<V: Display>(expr: V) -> Attr<V> {
    Attr {
        name: "data-text",
        value: expr,
    }
}

pub fn show<T>(key: SignalKey<T>) -> Attr<SignalRef> {
    Attr {
        name: "data-show",
        value: key.reference(),
    }
}

pub fn show_expr<V: Display>(expr: V) -> Attr<V> {
    Attr {
        name: "data-show",
        value: expr,
    }
}

pub fn class_when<V: Display>(class_name: &'static str, expr: V) -> DynAttr<PrefixedName, V> {
    DynAttr {
        name: PrefixedName {
            prefix: "data-class:",
            name: class_name,
        },
        value: expr,
    }
}

pub fn init<V: Display>(action: V) -> Attr<V> {
    Attr {
        name: "data-init",
        value: action,
    }
}

pub fn on_interval<V: Display>(interval: OnInterval, action: V) -> DynAttr<OnInterval, V> {
    DynAttr {
        name: interval,
        value: action,
    }
}

pub fn computed<V: Display>(name: &'static str, expr: V) -> DynAttr<PrefixedName, V> {
    DynAttr {
        name: PrefixedName {
            prefix: "data-computed:",
            name,
        },
        value: expr,
    }
}

pub fn effect<V: Display>(expr: V) -> Attr<V> {
    Attr {
        name: "data-effect",
        value: expr,
    }
}

pub fn ignore(enabled: bool) -> BoolAttr {
    BoolAttr {
        name: "data-ignore",
        enabled,
    }
}

pub fn ignore_morph(enabled: bool) -> BoolAttr {
    BoolAttr {
        name: "data-ignore-morph",
        enabled,
    }
}

pub fn preserve_attr<V: Display>(value: V) -> Attr<V> {
    Attr {
        name: "data-preserve-attr",
        value,
    }
}

pub trait SseEvent {
    fn write_event(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, AsRefStr)]
#[strum(serialize_all = "kebab-case")]
pub enum PatchMode {
    Outer,
    Inner,
    Replace,
    Prepend,
    Append,
    Before,
    After,
    Remove,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, AsRefStr)]
pub enum PatchNamespace {
    Svg,
    MathML,
}

pub struct PatchElements<T> {
    pub selector: Option<String>,
    pub mode: PatchMode,
    pub namespace: Option<PatchNamespace>,
    pub view_transition: bool,
    pub elements: T,
}

impl<T: Html> PatchElements<T> {
    pub fn new(elements: T) -> Self {
        Self {
            selector: None,
            mode: PatchMode::Outer,
            namespace: None,
            view_transition: false,
            elements,
        }
    }
}

impl<T: Html> SseEvent for PatchElements<T> {
    fn write_event(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "event: datastar-patch-elements")?;

        if let Some(ref selector) = self.selector {
            writeln!(f, "data: selector {selector}")?;
        }

        if self.mode != PatchMode::Outer {
            writeln!(f, "data: mode {}", self.mode.as_ref())?;
        }

        if let Some(namespace) = self.namespace {
            writeln!(f, "data: namespace {}", namespace.as_ref())?;
        }

        if self.view_transition {
            writeln!(f, "data: useViewTransition {}", self.view_transition)?;
        }

        let mut lines = ElementLines {
            f,
            line_open: false,
            pending_cr: false,
        };
        write!(lines, "{}", Rendered(&self.elements))?;
        lines.finish()?;

        writeln!(f)?;

        Ok(())
    }
}

impl<T: Html> Display for PatchElements<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_event(f)
    }
}

#[cfg(feature = "axum")]
impl<T: Html> IntoResponse for PatchElements<T> {
    fn into_response(self) -> Response {
        SseEvents(self).into_response()
    }
}

pub struct PatchSignals {
    pub only_if_missing: bool,
    pub signals: SignalMap,
}

impl PatchSignals {
    pub fn new(signals: SignalMap) -> Self {
        Self {
            only_if_missing: false,
            signals,
        }
    }

    pub fn from_entries(entries: Vec<SignalEntry>) -> Self {
        Self::new(SignalMap::from_entries(entries))
    }

    pub fn from_signals<S: Signals>(signals: &S) -> Result<Self, Error> {
        Ok(Self::new(signals.signal_map()?))
    }
}

impl SseEvent for PatchSignals {
    fn write_event(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "event: datastar-patch-signals")?;

        if self.only_if_missing {
            writeln!(f, "data: onlyIfMissing {}", self.only_if_missing)?;
        }

        writeln!(f, "data: signals {}", self.signals)?;
        writeln!(f)?;

        Ok(())
    }
}

impl Display for PatchSignals {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_event(f)
    }
}

#[cfg(feature = "axum")]
impl IntoResponse for PatchSignals {
    fn into_response(self) -> Response {
        SseEvents(self).into_response()
    }
}

pub struct SseEvents<T>(pub T);

impl<T: SseEvent> Display for SseEvents<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.write_event(f)
    }
}

#[cfg(feature = "axum")]
impl<T: SseEvent> IntoResponse for SseEvents<T> {
    fn into_response(self) -> Response {
        (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "text/event-stream"),
                (header::CACHE_CONTROL, "no-cache"),
            ],
            self.to_string(),
        )
            .into_response()
    }
}

impl SseEvent for () {
    fn write_event(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}

impl<E: SseEvent + ?Sized> SseEvent for &E {
    fn write_event(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).write_event(f)
    }
}

impl<E: SseEvent> SseEvent for Option<E> {
    fn write_event(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(event) = self {
            event.write_event(f)?;
        }
        Ok(())
    }
}

impl<L: SseEvent, R: SseEvent> SseEvent for Either<L, R> {
    fn write_event(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Either::Left(left) => left.write_event(f),
            Either::Right(right) => right.write_event(f),
        }
    }
}

impl<E: SseEvent> SseEvent for Vec<E> {
    fn write_event(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for event in self {
            event.write_event(f)?;
        }
        Ok(())
    }
}

macro_rules! impl_sse_tuples {
    ($($idx:tt : $name:ident),+) => {
        impl<$($name: SseEvent),+> SseEvent for ($($name,)+) {
            fn write_event(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                $(self.$idx.write_event(f)?;)+
                Ok(())
            }
        }
    };
}

impl_sse_tuples!(0: E0);
impl_sse_tuples!(0: E0, 1: E1);
impl_sse_tuples!(0: E0, 1: E1, 2: E2);
impl_sse_tuples!(0: E0, 1: E1, 2: E2, 3: E3);
impl_sse_tuples!(0: E0, 1: E1, 2: E2, 3: E3, 4: E4);
impl_sse_tuples!(0: E0, 1: E1, 2: E2, 3: E3, 4: E4, 5: E5);
impl_sse_tuples!(0: E0, 1: E1, 2: E2, 3: E3, 4: E4, 5: E5, 6: E6);
impl_sse_tuples!(0: E0, 1: E1, 2: E2, 3: E3, 4: E4, 5: E5, 6: E6, 7: E7);

#[cfg(feature = "axum")]
struct EventFrames<S> {
    stream: Pin<Box<S>>,
}

#[cfg(feature = "axum")]
impl<S, E> Stream for EventFrames<S>
where
    S: Stream<Item = E>,
    E: SseEvent,
{
    type Item = Result<Bytes, Infallible>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        match self.stream.as_mut().poll_next(cx) {
            Poll::Ready(Some(event)) => {
                Poll::Ready(Some(Ok(Bytes::from(SseEvents(event).to_string()))))
            }
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending => Poll::Pending,
        }
    }
}

#[cfg(feature = "axum")]
pub struct SseStream<S> {
    pub stream: S,
}

#[cfg(feature = "axum")]
impl<S> SseStream<S> {
    pub fn new(stream: S) -> Self {
        Self { stream }
    }
}

#[cfg(feature = "axum")]
impl<S, E> IntoResponse for SseStream<S>
where
    S: Stream<Item = E> + Send + 'static,
    E: SseEvent + 'static,
{
    fn into_response(self) -> Response {
        let frames = EventFrames {
            stream: Box::pin(self.stream),
        };
        (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "text/event-stream"),
                (header::CACHE_CONTROL, "no-cache"),
            ],
            Body::from_stream(frames),
        )
            .into_response()
    }
}

struct ElementLines<'a, 'b> {
    f: &'a mut fmt::Formatter<'b>,
    line_open: bool,
    pending_cr: bool,
}

impl ElementLines<'_, '_> {
    fn write_visible(&mut self, ch: char) -> fmt::Result {
        if !self.line_open {
            write!(self.f, "data: elements ")?;
            self.line_open = true;
        }
        self.f.write_char(ch)
    }

    fn end_line(&mut self) -> fmt::Result {
        if !self.line_open {
            write!(self.f, "data: elements ")?;
        }
        writeln!(self.f)?;
        self.line_open = false;
        Ok(())
    }

    fn finish(mut self) -> fmt::Result {
        if self.pending_cr {
            self.write_visible('\r')?;
        }
        if self.line_open {
            writeln!(self.f)?;
        }
        Ok(())
    }
}

impl Write for ElementLines<'_, '_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for ch in s.chars() {
            if self.pending_cr {
                self.pending_cr = false;
                if ch == '\n' {
                    self.end_line()?;
                    continue;
                }
                self.write_visible('\r')?;
            }
            if ch == '\n' {
                self.end_line()?;
            } else if ch == '\r' {
                self.pending_cr = true;
            } else {
                self.write_visible(ch)?;
            }
        }
        Ok(())
    }
}
