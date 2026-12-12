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
use std::borrow::Cow;
use std::fmt::{self, Display, Write};
use std::marker::PhantomData;
#[cfg(feature = "axum")]
use std::mem::DropGuard;
#[cfg(feature = "axum")]
use std::pin::Pin;
#[cfg(feature = "axum")]
use std::task::{Context, Poll};
use std::time::Duration;

use crate::attr::{Attr, AttrValue, BoolAttr, ClassNames, ClassTokens};
use crate::html::{Attrs, Either, EscapedAttr, Html, Rendered};
use crate::route::{MethodRoute, Route};
use crate::signal::{
    Assign, ComputedKey, ExprDisplay, RawExpr, SignalExpr, SignalJson, SignalJsonRef, SignalKey,
    SignalMap, SignalPatch, Signals, Toggle, write_json_value,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selector {
    Id(&'static str),
    Css(Cow<'static, str>),
}

impl Selector {
    pub const fn id(name: &'static str) -> Self {
        Self::Id(name)
    }

    pub const fn css(selector: &'static str) -> Self {
        Self::Css(Cow::Borrowed(selector))
    }
}

impl Display for Selector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Id(name) => write!(f, "#{name}"),
            Self::Css(selector) => f.write_str(selector),
        }
    }
}

pub trait TargetSelector {
    fn write_selector(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result;
}

impl TargetSelector for Selector {
    fn write_selector(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Display::fmt(self, f)
    }
}

impl TargetSelector for &str {
    fn write_selector(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self)
    }
}

impl TargetSelector for String {
    fn write_selector(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self)
    }
}

impl TargetSelector for Cow<'_, str> {
    fn write_selector(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self)
    }
}

pub struct Target<C = ()> {
    pub name: &'static str,
    component: PhantomData<fn() -> C>,
}

impl<C> Target<C> {
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            component: PhantomData,
        }
    }

    pub const fn id(&self) -> Attr<&'static str> {
        Attr {
            name: "id",
            value: self.name,
        }
    }

    pub const fn selector(&self) -> Selector {
        Selector::Id(self.name)
    }
}

impl<C> Copy for Target<C> {}

impl<C> Clone for Target<C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<C> fmt::Debug for Target<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Target").field(&self.name).finish()
    }
}

impl<C> PartialEq for Target<C> {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl<C> Eq for Target<C> {}

impl<C> Attrs for Target<C> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, " id=\"{}\"", EscapedAttr(self.name))
    }
}

impl<C> TargetSelector for Target<C> {
    fn write_selector(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}", self.name)
    }
}

pub struct KeyedTarget<K, C = ()> {
    pub prefix: &'static str,
    marker: PhantomData<fn(K) -> C>,
}

impl<K, C> KeyedTarget<K, C> {
    pub const fn new(prefix: &'static str) -> Self {
        Self {
            prefix,
            marker: PhantomData,
        }
    }

    pub const fn at(&self, key: K) -> TargetKey<K, C> {
        TargetKey {
            prefix: self.prefix,
            key,
            component: PhantomData,
        }
    }
}

impl<K, C> Copy for KeyedTarget<K, C> {}

impl<K, C> Clone for KeyedTarget<K, C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<K, C> fmt::Debug for KeyedTarget<K, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("KeyedTarget").field(&self.prefix).finish()
    }
}

pub struct TargetKey<K, C = ()> {
    pub prefix: &'static str,
    pub key: K,
    component: PhantomData<fn() -> C>,
}

impl<K: Copy, C> Copy for TargetKey<K, C> {}

impl<K: Clone, C> Clone for TargetKey<K, C> {
    fn clone(&self) -> Self {
        Self {
            prefix: self.prefix,
            key: self.key.clone(),
            component: PhantomData,
        }
    }
}

impl<K: fmt::Debug, C> fmt::Debug for TargetKey<K, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TargetKey")
            .field("prefix", &self.prefix)
            .field("key", &self.key)
            .finish()
    }
}

impl<K: PartialEq, C> PartialEq for TargetKey<K, C> {
    fn eq(&self, other: &Self) -> bool {
        self.prefix == other.prefix && self.key == other.key
    }
}

impl<K: Eq, C> Eq for TargetKey<K, C> {}

impl<K: Display, C> Attrs for TargetKey<K, C> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            " id=\"{}{}\"",
            EscapedAttr(self.prefix),
            EscapedAttr(&self.key)
        )
    }
}

impl<K: Display, C> TargetSelector for TargetKey<K, C> {
    fn write_selector(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}{}", self.prefix, self.key)
    }
}

pub trait PatchTarget<C>: TargetSelector {}

impl<C> PatchTarget<C> for Target<C> {}
impl<K: Display, C> PatchTarget<C> for TargetKey<K, C> {}

#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be used as a Datastar action",
    label = "`{Self}` does not implement `bluth::datastar::IntoAction`",
    note = "pass a `#[derive(Route)]` with an HTTP method, `Action::Get/Post/Put/Patch/Delete(...)`, `ActionRequest`, `Assign(key, value)`, or `RawExpr(...)`"
)]
pub trait IntoAction {
    fn write_action(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result;
}

struct ActionDisplay<'a, A: ?Sized>(&'a A);

impl<A: IntoAction + ?Sized> Display for ActionDisplay<'_, A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.write_action(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action<P = String> {
    Get(P),
    Post(P),
    Put(P),
    Patch(P),
    Query(P),
    Delete(P),
}

impl<P: Display> Display for Action<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Action::Get(path) => write!(f, "@get('{path}')"),
            Action::Post(path) => write!(f, "@post('{path}')"),
            Action::Put(path) => write!(f, "@put('{path}')"),
            Action::Patch(path) => write!(f, "@patch('{path}')"),
            Action::Query(path) => write!(f, "@query('{path}')"),
            Action::Delete(path) => write!(f, "@delete('{path}')"),
        }
    }
}

impl<P: Display> IntoAction for Action<P> {
    fn write_action(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Display::fmt(self, f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SignalFilter {
    pub include: Option<&'static str>,
    pub exclude: Option<&'static str>,
}

impl SignalFilter {
    pub const fn is_empty(&self) -> bool {
        self.include.is_none() && self.exclude.is_none()
    }

    fn write_js(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("{")?;
        let mut wrote = false;
        if let Some(inc) = self.include {
            write!(f, "include: /{inc}/")?;
            wrote = true;
        }
        if let Some(exc) = self.exclude {
            if wrote {
                f.write_str(", ")?;
            }
            write!(f, "exclude: /{exc}/")?;
        }
        f.write_str("}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Peek<E>(pub E);

impl<E: SignalExpr> SignalExpr for Peek<E> {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("@peek(() => ")?;
        self.0.write_expr(f)?;
        f.write_str(")")
    }
}

impl<E: SignalExpr> Display for Peek<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetAll<V> {
    pub value: V,
    pub filter: SignalFilter,
}

impl<V> SetAll<V> {
    pub const fn new(value: V) -> Self {
        Self {
            value,
            filter: SignalFilter {
                include: None,
                exclude: None,
            },
        }
    }
}

impl<V: serde::Serialize> SignalExpr for SetAll<V> {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("@setAll(")?;
        write_json_value(&self.value, f)?;
        if !self.filter.is_empty() {
            f.write_str(", ")?;
            self.filter.write_js(f)?;
        }
        f.write_str(")")
    }
}

impl<V: serde::Serialize> Display for SetAll<V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

impl<V: serde::Serialize> IntoAction for SetAll<V> {
    fn write_action(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ToggleAll {
    pub filter: SignalFilter,
}

impl ToggleAll {
    pub const fn new() -> Self {
        Self {
            filter: SignalFilter {
                include: None,
                exclude: None,
            },
        }
    }
}

impl SignalExpr for ToggleAll {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("@toggleAll(")?;
        if !self.filter.is_empty() {
            self.filter.write_js(f)?;
        }
        f.write_str(")")
    }
}

impl Display for ToggleAll {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

impl IntoAction for ToggleAll {
    fn write_action(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RequestCancellation {
    #[default]
    Auto,
    Cleanup,
    Disabled,
}

impl RequestCancellation {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Cleanup => "cleanup",
            Self::Disabled => "disabled",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetryStrategy {
    Auto,
    Error,
    Always,
    Never,
}

impl RetryStrategy {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Error => "error",
            Self::Always => "always",
            Self::Never => "never",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ActionOptions {
    pub content_type: Option<&'static str>,
    pub filter_signals: SignalFilter,
    pub open_when_hidden: bool,
    pub request_cancellation: RequestCancellation,
    pub retry: Option<RetryStrategy>,
    pub retry_interval: Option<Duration>,
    pub retry_max_count: Option<u32>,
}

impl ActionOptions {
    pub const PERSISTENT: Self = Self {
        content_type: None,
        filter_signals: SignalFilter {
            include: None,
            exclude: None,
        },
        open_when_hidden: false,
        request_cancellation: RequestCancellation::Disabled,
        retry: None,
        retry_interval: None,
        retry_max_count: None,
    };

    pub const fn is_empty(&self) -> bool {
        self.content_type.is_none()
            && self.filter_signals.is_empty()
            && !self.open_when_hidden
            && matches!(self.request_cancellation, RequestCancellation::Auto)
            && self.retry.is_none()
            && self.retry_interval.is_none()
            && self.retry_max_count.is_none()
    }

    fn write_js(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut wrote = false;
        let sep = |f: &mut fmt::Formatter<'_>, wrote: &mut bool| -> fmt::Result {
            if *wrote {
                f.write_str(", ")?;
            }
            *wrote = true;
            Ok(())
        };
        f.write_str("{")?;
        if let Some(ct) = self.content_type {
            sep(f, &mut wrote)?;
            f.write_str("contentType: ")?;
            write_json_value(ct, f)?;
        }
        if !self.filter_signals.is_empty() {
            sep(f, &mut wrote)?;
            f.write_str("filterSignals: ")?;
            self.filter_signals.write_js(f)?;
        }
        if self.open_when_hidden {
            sep(f, &mut wrote)?;
            f.write_str("openWhenHidden: true")?;
        }
        if !matches!(self.request_cancellation, RequestCancellation::Auto) {
            sep(f, &mut wrote)?;
            write!(f, "requestCancellation: '{}'", self.request_cancellation.as_str())?;
        }
        if let Some(retry) = self.retry {
            sep(f, &mut wrote)?;
            write!(f, "retry: '{}'", retry.as_str())?;
        }
        if let Some(interval) = self.retry_interval {
            sep(f, &mut wrote)?;
            write!(f, "retryInterval: {}", interval.as_millis())?;
        }
        if let Some(max) = self.retry_max_count {
            sep(f, &mut wrote)?;
            write!(f, "retryMaxCount: {max}")?;
        }
        f.write_str("}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActionRequest<R> {
    pub route: R,
    pub options: ActionOptions,
}

impl<R: MethodRoute> ActionRequest<R> {
    pub const fn new(route: R, options: ActionOptions) -> Self {
        Self { route, options }
    }

    pub const fn persistent(route: R) -> Self {
        Self {
            route,
            options: ActionOptions::PERSISTENT,
        }
    }
}

impl<R: MethodRoute> Display for ActionRequest<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}('{}", R::METHOD.datastar_fn(), self.route)?;
        if self.options.is_empty() {
            f.write_str("')")
        } else {
            f.write_str("', ")?;
            self.options.write_js(f)?;
            f.write_str(")")
        }
    }
}

impl<R: MethodRoute> IntoAction for ActionRequest<R> {
    fn write_action(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Display::fmt(self, f)
    }
}

impl<R: MethodRoute> IntoAction for R {
    fn write_action(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}('{}')", R::METHOD.datastar_fn(), self)
    }
}

impl<T, V: crate::signal::SignalValue<T>> IntoAction for Assign<T, V> {
    fn write_action(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

impl IntoAction for Toggle {
    fn write_action(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

impl<V: Display> IntoAction for RawExpr<V> {
    fn write_action(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Click,
    Submit,
    Input,
    Change,
    Keydown,
    Keyup,
    Focus,
    Blur,
    Load,
    DatastarFetch,
    Custom(&'static str),
}

impl Event {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Click => "click",
            Self::Submit => "submit",
            Self::Input => "input",
            Self::Change => "change",
            Self::Keydown => "keydown",
            Self::Keyup => "keyup",
            Self::Focus => "focus",
            Self::Blur => "blur",
            Self::Load => "load",
            Self::DatastarFetch => "datastar-fetch",
            Self::Custom(name) => name,
        }
    }
}

impl Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct On<V> {
    pub event: Event,
    pub action: V,
    pub prevent: bool,
    pub stop: bool,
    pub once: bool,
    pub outside: bool,
    pub window: bool,
    pub document: bool,
    pub capture: bool,
    pub passive: bool,
    pub case: Option<&'static str>,
    pub delay: Option<Duration>,
    pub debounce: Option<Duration>,
    pub debounce_leading: bool,
    pub debounce_notrailing: bool,
    pub throttle: Option<Duration>,
    pub throttle_noleading: bool,
    pub throttle_trailing: bool,
    pub view_transition: bool,
}

impl<V> On<V> {
    pub const fn new(event: Event, action: V) -> Self {
        Self {
            event,
            action,
            prevent: false,
            stop: false,
            once: false,
            outside: false,
            window: false,
            document: false,
            capture: false,
            passive: false,
            case: None,
            delay: None,
            debounce: None,
            debounce_leading: false,
            debounce_notrailing: false,
            throttle: None,
            throttle_noleading: false,
            throttle_trailing: false,
            view_transition: false,
        }
    }
}

impl<V: IntoAction> Attrs for On<V> {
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
        if self.capture {
            f.write_str("__capture")?;
        }
        if self.passive {
            f.write_str("__passive")?;
        }
        if let Some(case) = self.case {
            write!(f, "__case.{case}")?;
        }
        if let Some(duration) = self.delay {
            f.write_str("__delay.")?;
            write_duration(f, duration)?;
        }
        if let Some(duration) = self.debounce {
            f.write_str("__debounce.")?;
            write_duration(f, duration)?;
            if self.debounce_leading {
                f.write_str(".leading")?;
            }
            if self.debounce_notrailing {
                f.write_str(".notrailing")?;
            }
        }
        if let Some(duration) = self.throttle {
            f.write_str("__throttle.")?;
            write_duration(f, duration)?;
            if self.throttle_noleading {
                f.write_str(".noleading")?;
            }
            if self.throttle_trailing {
                f.write_str(".trailing")?;
            }
        }
        if self.view_transition {
            f.write_str("__viewtransition")?;
        }
        write!(f, "=\"{}\"", EscapedAttr(ActionDisplay(&self.action)))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnInterval<V> {
    pub duration: Duration,
    pub action: V,
    pub leading: bool,
    pub view_transition: bool,
}

impl<V> OnInterval<V> {
    pub const fn new(duration: Duration, action: V) -> Self {
        Self {
            duration,
            action,
            leading: false,
            view_transition: false,
        }
    }
}

impl<V: IntoAction> Attrs for OnInterval<V> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(" data-on-interval__duration.")?;
        write_duration(f, self.duration)?;
        if self.leading {
            f.write_str(".leading")?;
        }
        if self.view_transition {
            f.write_str("__viewtransition")?;
        }
        write!(f, "=\"{}\"", EscapedAttr(ActionDisplay(&self.action)))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnIntersect<V> {
    pub action: V,
    pub once: bool,
    pub exit: bool,
    pub half: bool,
    pub full: bool,
    pub threshold: Option<u8>,
    pub delay: Option<Duration>,
    pub debounce: Option<Duration>,
    pub debounce_leading: bool,
    pub debounce_notrailing: bool,
    pub throttle: Option<Duration>,
    pub throttle_noleading: bool,
    pub throttle_trailing: bool,
    pub view_transition: bool,
}

impl<V> OnIntersect<V> {
    pub const fn new(action: V) -> Self {
        Self {
            action,
            once: false,
            exit: false,
            half: false,
            full: false,
            threshold: None,
            delay: None,
            debounce: None,
            debounce_leading: false,
            debounce_notrailing: false,
            throttle: None,
            throttle_noleading: false,
            throttle_trailing: false,
            view_transition: false,
        }
    }
}

impl<V: IntoAction> Attrs for OnIntersect<V> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(" data-on-intersect")?;
        if self.once {
            f.write_str("__once")?;
        }
        if self.exit {
            f.write_str("__exit")?;
        }
        if self.half {
            f.write_str("__half")?;
        }
        if self.full {
            f.write_str("__full")?;
        }
        if let Some(threshold) = self.threshold {
            write!(f, "__threshold.{threshold}")?;
        }
        if let Some(duration) = self.delay {
            f.write_str("__delay.")?;
            write_duration(f, duration)?;
        }
        if let Some(duration) = self.debounce {
            f.write_str("__debounce.")?;
            write_duration(f, duration)?;
            if self.debounce_leading {
                f.write_str(".leading")?;
            }
            if self.debounce_notrailing {
                f.write_str(".notrailing")?;
            }
        }
        if let Some(duration) = self.throttle {
            f.write_str("__throttle.")?;
            write_duration(f, duration)?;
            if self.throttle_noleading {
                f.write_str(".noleading")?;
            }
            if self.throttle_trailing {
                f.write_str(".trailing")?;
            }
        }
        if self.view_transition {
            f.write_str("__viewtransition")?;
        }
        write!(f, "=\"{}\"", EscapedAttr(ActionDisplay(&self.action)))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnSignalPatch<V> {
    pub action: V,
    pub delay: Option<Duration>,
    pub debounce: Option<Duration>,
    pub debounce_leading: bool,
    pub debounce_notrailing: bool,
    pub throttle: Option<Duration>,
    pub throttle_noleading: bool,
    pub throttle_trailing: bool,
}

impl<V> OnSignalPatch<V> {
    pub const fn new(action: V) -> Self {
        Self {
            action,
            delay: None,
            debounce: None,
            debounce_leading: false,
            debounce_notrailing: false,
            throttle: None,
            throttle_noleading: false,
            throttle_trailing: false,
        }
    }
}

impl<V: IntoAction> Attrs for OnSignalPatch<V> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(" data-on-signal-patch")?;
        if let Some(duration) = self.delay {
            f.write_str("__delay.")?;
            write_duration(f, duration)?;
        }
        if let Some(duration) = self.debounce {
            f.write_str("__debounce.")?;
            write_duration(f, duration)?;
            if self.debounce_leading {
                f.write_str(".leading")?;
            }
            if self.debounce_notrailing {
                f.write_str(".notrailing")?;
            }
        }
        if let Some(duration) = self.throttle {
            f.write_str("__throttle.")?;
            write_duration(f, duration)?;
            if self.throttle_noleading {
                f.write_str(".noleading")?;
            }
            if self.throttle_trailing {
                f.write_str(".trailing")?;
            }
        }
        write!(f, "=\"{}\"", EscapedAttr(ActionDisplay(&self.action)))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnSignalPatchFilter {
    pub filter: SignalFilter,
}

impl OnSignalPatchFilter {
    pub const fn new(filter: SignalFilter) -> Self {
        Self { filter }
    }
}

impl Attrs for OnSignalPatchFilter {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(" data-on-signal-patch-filter=\"")?;
        self.filter.write_js(f)?;
        f.write_str("\"")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct JsonSignals {
    pub filter: SignalFilter,
    pub terse: bool,
}

impl JsonSignals {
    pub const fn new() -> Self {
        Self {
            filter: SignalFilter {
                include: None,
                exclude: None,
            },
            terse: false,
        }
    }
}

impl Attrs for JsonSignals {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(" data-json-signals")?;
        if self.terse {
            f.write_str("__terse")?;
        }
        if !self.filter.is_empty() {
            f.write_str("=\"")?;
            self.filter.write_js(f)?;
            f.write_str("\"")?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InitialSignals<S> {
    pub signals: S,
    pub only_if_missing: bool,
}

impl<S: Signals> InitialSignals<S> {
    pub const fn new(signals: S) -> Self {
        Self {
            signals,
            only_if_missing: false,
        }
    }
}

impl<S: Signals> Attrs for InitialSignals<S> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.only_if_missing {
            write!(
                f,
                " data-signals__ifmissing=\"{}\"",
                EscapedAttr(SignalJsonRef(&self.signals))
            )
        } else {
            write!(
                f,
                " data-signals=\"{}\"",
                EscapedAttr(SignalJsonRef(&self.signals))
            )
        }
    }
}

pub struct Bind<T> {
    pub key: SignalKey<T>,
    pub prop: Option<&'static str>,
    pub event: Option<&'static str>,
    pub case: Option<&'static str>,
}

impl<T> Bind<T> {
    pub const fn new(key: SignalKey<T>) -> Self {
        Self {
            key,
            prop: None,
            event: None,
            case: None,
        }
    }
}

impl<T> Copy for Bind<T> {}

impl<T> Clone for Bind<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Attrs for Bind<T> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.prop.is_none() && self.event.is_none() && self.case.is_none() {
            return write!(f, " data-bind=\"{}\"", EscapedAttr(self.key.name));
        }
        f.write_str(" data-bind:")?;
        write_kebab_key(f, self.key.name)?;
        if let Some(case) = self.case {
            write!(f, "__case.{case}")?;
        }
        if let Some(prop) = self.prop {
            write!(f, "__prop.{prop}")?;
        }
        if let Some(event) = self.event {
            write!(f, "__event.{event}")?;
        }
        Ok(())
    }
}

fn write_kebab_key(f: &mut fmt::Formatter<'_>, name: &str) -> fmt::Result {
    let mut prev_lower_or_digit = false;
    for ch in name.chars() {
        if ch.is_ascii_uppercase() {
            if prev_lower_or_digit {
                f.write_char('-')?;
            }
            f.write_char(ch.to_ascii_lowercase())?;
            prev_lower_or_digit = false;
        } else {
            f.write_char(ch)?;
            prev_lower_or_digit = ch.is_ascii_lowercase() || ch.is_ascii_digit();
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ignore {
    pub enabled: bool,
    pub self_only: bool,
}

impl Ignore {
    pub const fn new() -> Self {
        Self {
            enabled: true,
            self_only: false,
        }
    }
}

impl Default for Ignore {
    fn default() -> Self {
        Self::new()
    }
}

impl Attrs for Ignore {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.enabled {
            return Ok(());
        }
        if self.self_only {
            f.write_str(" data-ignore__self")
        } else {
            f.write_str(" data-ignore")
        }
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

pub const fn signals<S: Signals>(state: S) -> SignalJson<S> {
    SignalJson(state)
}

pub const fn signal_map(map: SignalMap) -> Attr<SignalMap> {
    Attr {
        name: "data-signals",
        value: map,
    }
}

pub const fn bind<T>(key: SignalKey<T>) -> Bind<T> {
    Bind::new(key)
}

pub const fn indicator<T>(key: SignalKey<T>) -> Attr<&'static str> {
    Attr {
        name: "data-indicator",
        value: key.name,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextExpr<E>(pub E);

impl<E: SignalExpr> Attrs for TextExpr<E> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, " data-text=\"{}\"", EscapedAttr(ExprDisplay(&self.0)))
    }
}

pub const fn text<E: SignalExpr>(expr: E) -> TextExpr<E> {
    TextExpr(expr)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Show<E>(pub E);

impl<E: SignalExpr> Attrs for Show<E> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, " data-show=\"{}\"", EscapedAttr(ExprDisplay(&self.0)))
    }
}

pub const fn show<E: SignalExpr>(expr: E) -> Show<E> {
    Show(expr)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassWhen<E> {
    pub name: &'static str,
    pub expr: E,
}

impl<E: SignalExpr> Attrs for ClassWhen<E> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            " data-class:{}=\"{}\"",
            self.name,
            EscapedAttr(ExprDisplay(&self.expr))
        )
    }
}

pub const fn class_when<E: SignalExpr>(class_name: &'static str, expr: E) -> ClassWhen<E> {
    ClassWhen {
        name: class_name,
        expr,
    }
}

struct JsSingleQuoted<T>(T);

impl<T: Display> Display for JsSingleQuoted<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        struct Escaper<'a, 'b>(&'a mut fmt::Formatter<'b>);

        impl Write for Escaper<'_, '_> {
            fn write_str(&mut self, s: &str) -> fmt::Result {
                for ch in s.chars() {
                    match ch {
                        '\\' => self.0.write_str("\\\\")?,
                        '\'' => self.0.write_str("\\'")?,
                        '\n' => self.0.write_str("\\n")?,
                        '\r' => self.0.write_str("\\r")?,
                        other => self.0.write_char(other)?,
                    }
                }
                Ok(())
            }
        }

        write!(Escaper(f), "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassesWhen<C, E> {
    pub classes: C,
    pub expr: E,
}

impl<C: ClassTokens, E: SignalExpr> Attrs for ClassesWhen<C, E> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            " data-class=\"{{'{}': {}}}\"",
            EscapedAttr(JsSingleQuoted(ClassNames(&self.classes))),
            EscapedAttr(ExprDisplay(&self.expr))
        )
    }
}

pub const fn classes_when<C: ClassTokens, E: SignalExpr>(
    classes: C,
    expr: E,
) -> ClassesWhen<C, E> {
    ClassesWhen { classes, expr }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttrExpr<E> {
    pub name: &'static str,
    pub expr: E,
}

impl<E: SignalExpr> Attrs for AttrExpr<E> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            " data-attr:{}=\"{}\"",
            self.name,
            EscapedAttr(ExprDisplay(&self.expr))
        )
    }
}

pub const fn attr<E: SignalExpr>(attr_name: &'static str, expr: E) -> AttrExpr<E> {
    AttrExpr {
        name: attr_name,
        expr,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StyleExpr<E> {
    pub property: &'static str,
    pub expr: E,
}

impl<E: SignalExpr> Attrs for StyleExpr<E> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            " data-style:{}=\"{}\"",
            self.property,
            EscapedAttr(ExprDisplay(&self.expr))
        )
    }
}

pub const fn style<E: SignalExpr>(property: &'static str, expr: E) -> StyleExpr<E> {
    StyleExpr { property, expr }
}

pub const fn ref_(name: &'static str) -> Attr<&'static str> {
    Attr {
        name: "data-ref",
        value: name,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Init<A> {
    pub action: A,
    pub delay: Option<Duration>,
    pub view_transition: bool,
}

impl<A> Init<A> {
    pub const fn new(action: A) -> Self {
        Self {
            action,
            delay: None,
            view_transition: false,
        }
    }
}

impl<A: IntoAction> Attrs for Init<A> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(" data-init")?;
        if let Some(duration) = self.delay {
            f.write_str("__delay.")?;
            write_duration(f, duration)?;
        }
        if self.view_transition {
            f.write_str("__viewtransition")?;
        }
        write!(f, "=\"{}\"", EscapedAttr(ActionDisplay(&self.action)))
    }
}

pub const fn init<A: IntoAction>(action: A) -> Init<A> {
    Init::new(action)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Computed<E> {
    pub name: &'static str,
    pub expr: E,
}

impl<E: SignalExpr> Attrs for Computed<E> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(" data-computed:")?;
        write_kebab_key(f, self.name)?;
        write!(f, "=\"{}\"", EscapedAttr(ExprDisplay(&self.expr)))
    }
}

pub const fn computed<T, E: SignalExpr>(key: ComputedKey<T>, expr: E) -> Computed<E> {
    Computed {
        name: key.name,
        expr,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Effect<E>(pub E);

impl<E: SignalExpr> Attrs for Effect<E> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, " data-effect=\"{}\"", EscapedAttr(ExprDisplay(&self.0)))
    }
}

pub const fn effect<E: SignalExpr>(expr: E) -> Effect<E> {
    Effect(expr)
}

pub const fn ignore(enabled: bool) -> Ignore {
    Ignore {
        enabled,
        self_only: false,
    }
}

pub const fn ignore_morph(enabled: bool) -> BoolAttr {
    BoolAttr {
        name: "data-ignore-morph",
        enabled,
    }
}

pub const fn preserve_attr<V: AttrValue>(value: V) -> Attr<V> {
    Attr {
        name: "data-preserve-attr",
        value,
    }
}

pub const fn nonce<V: AttrValue>(value: V) -> Attr<V> {
    Attr {
        name: "data-nonce",
        value,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ErrorText(pub SignalKey<String>);

impl Attrs for ErrorText {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, " data-show=\"${0}\" data-text=\"${0}\"", self.0.name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoadTrigger {
    #[default]
    Init,
    Visible,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deferred<C, R, F = ()> {
    pub target: Target<C>,
    pub route: R,
    pub trigger: LoadTrigger,
    pub class: &'static str,
    pub hidden: bool,
    pub fallback: F,
}

impl<C, R, F> Deferred<C, R, F> {
    pub const fn new(target: Target<C>, route: R, fallback: F) -> Self {
        Self {
            target,
            route,
            trigger: LoadTrigger::Init,
            class: "",
            hidden: false,
            fallback,
        }
    }
}

impl<C, R: IntoAction, F: Html> Html for Deferred<C, R, F> {
    fn write_html(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<div")?;
        self.target.write_attrs(f)?;
        if !self.class.is_empty() {
            write!(f, " class=\"{}\"", EscapedAttr(self.class))?;
        }
        if self.hidden {
            f.write_str(" hidden")?;
        }
        match self.trigger {
            LoadTrigger::Init => {
                write!(f, " data-init=\"{}\"", EscapedAttr(ActionDisplay(&self.route)))?;
            }
            LoadTrigger::Visible => {
                write!(
                    f,
                    " data-on-intersect__once=\"{}\"",
                    EscapedAttr(ActionDisplay(&self.route))
                )?;
            }
        }
        f.write_str(">")?;
        self.fallback.write_html(f)?;
        f.write_str("</div>")
    }

    fn size_hint(&self) -> usize {
        self.target.name.len() + self.class.len() + 36 + self.fallback.size_hint()
    }
}

impl<C, R: IntoAction, F: Html> Display for Deferred<C, R, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_html(f)
    }
}

#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be sent as a Datastar SSE event",
    label = "`{Self}` does not implement `bluth::datastar::SseEvent`",
    note = "use `PatchElements`, `RemoveElements`, `PatchSignals`, `Redirect`, or a tuple of SSE events"
)]
pub trait SseEvent {
    fn write_event(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

impl PatchMode {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Outer => "outer",
            Self::Inner => "inner",
            Self::Replace => "replace",
            Self::Prepend => "prepend",
            Self::Append => "append",
            Self::Before => "before",
            Self::After => "after",
            Self::Remove => "remove",
        }
    }
}

impl Display for PatchMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatchNamespace {
    Svg,
    MathML,
}

impl PatchNamespace {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Svg => "svg",
            Self::MathML => "mathml",
        }
    }
}

impl Display for PatchNamespace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

pub struct PatchElements<T, S = Selector> {
    pub selector: Option<S>,
    pub mode: PatchMode,
    pub namespace: Option<PatchNamespace>,
    pub view_transition: bool,
    pub view_transition_selector: Option<Selector>,
    pub elements: T,
}

impl<T: Html> PatchElements<T, Selector> {
    pub const fn new(elements: T) -> Self {
        Self {
            selector: None,
            mode: PatchMode::Outer,
            namespace: None,
            view_transition: false,
            view_transition_selector: None,
            elements,
        }
    }
}

impl<T: Html, S: PatchTarget<T>> PatchElements<T, S> {
    pub const fn at(target: S, elements: T) -> Self {
        Self {
            selector: Some(target),
            mode: PatchMode::Outer,
            namespace: None,
            view_transition: false,
            view_transition_selector: None,
            elements,
        }
    }
}

impl<T: Html, S: TargetSelector> SseEvent for PatchElements<T, S> {
    fn write_event(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "event: datastar-patch-elements")?;

        if let Some(ref selector) = self.selector {
            f.write_str("data: selector ")?;
            selector.write_selector(f)?;
            writeln!(f)?;
        }

        if self.mode != PatchMode::Outer {
            writeln!(f, "data: mode {}", self.mode.as_str())?;
        }

        if let Some(namespace) = self.namespace {
            writeln!(f, "data: namespace {}", namespace.as_str())?;
        }

        if self.view_transition {
            writeln!(f, "data: useViewTransition {}", self.view_transition)?;
        }

        if let Some(ref vt_selector) = self.view_transition_selector {
            writeln!(f, "data: viewTransitionSelector {vt_selector}")?;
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

impl<T: Html, S: TargetSelector> Display for PatchElements<T, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_event(f)
    }
}

#[cfg(feature = "axum")]
impl<T: Html, S: TargetSelector> IntoResponse for PatchElements<T, S> {
    fn into_response(self) -> Response {
        SseEvents(self).into_response()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveElements<S = Selector> {
    pub selector: S,
    pub view_transition: bool,
    pub view_transition_selector: Option<Selector>,
}

impl<S: TargetSelector> RemoveElements<S> {
    pub const fn new(selector: S) -> Self {
        Self {
            selector,
            view_transition: false,
            view_transition_selector: None,
        }
    }
}

impl<S: TargetSelector> SseEvent for RemoveElements<S> {
    fn write_event(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "event: datastar-patch-elements")?;
        f.write_str("data: selector ")?;
        self.selector.write_selector(f)?;
        writeln!(f)?;
        writeln!(f, "data: mode remove")?;
        if self.view_transition {
            writeln!(f, "data: useViewTransition true")?;
        }
        if let Some(ref vt_selector) = self.view_transition_selector {
            writeln!(f, "data: viewTransitionSelector {vt_selector}")?;
        }
        writeln!(f)
    }
}

impl<S: TargetSelector> Display for RemoveElements<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_event(f)
    }
}

#[cfg(feature = "axum")]
impl<S: TargetSelector> IntoResponse for RemoveElements<S> {
    fn into_response(self) -> Response {
        SseEvents(self).into_response()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PatchSignals<P = SignalMap> {
    pub only_if_missing: bool,
    pub signals: P,
}

impl<P: SignalPatch> PatchSignals<P> {
    pub const fn new(signals: P) -> Self {
        Self {
            only_if_missing: false,
            signals,
        }
    }
}

impl<P: SignalPatch> SseEvent for PatchSignals<P> {
    fn write_event(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "event: datastar-patch-signals")?;

        if self.only_if_missing {
            writeln!(f, "data: onlyIfMissing true")?;
        }

        f.write_str("data: signals ")?;
        self.signals.write_signal_object(f)?;
        writeln!(f)?;
        writeln!(f)?;

        Ok(())
    }
}

impl<P: SignalPatch> Display for PatchSignals<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_event(f)
    }
}

#[cfg(feature = "axum")]
impl<P: SignalPatch> IntoResponse for PatchSignals<P> {
    fn into_response(self) -> Response {
        SseEvents(self).into_response()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SseComment<T = &'static str>(pub T);

impl<T: Display> SseEvent for SseComment<T> {
    fn write_event(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = self.0.to_string();
        if text.is_empty() {
            writeln!(f, ":")?;
        } else {
            for line in text.split('\n') {
                let line = line.strip_suffix('\r').unwrap_or(line);
                writeln!(f, ": {line}")?;
            }
        }
        writeln!(f)
    }
}

impl<T: Display> Display for SseComment<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_event(f)
    }
}

#[cfg(feature = "axum")]
impl<T: Display> IntoResponse for SseComment<T> {
    fn into_response(self) -> Response {
        SseEvents(self).into_response()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Redirect<R>(pub R);

impl<R: Route> SseEvent for Redirect<R> {
    fn write_event(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let url = self.0.path();
        writeln!(f, "event: datastar-patch-elements")?;
        writeln!(f, "data: selector body")?;
        writeln!(f, "data: mode append")?;
        f.write_str("data: elements <script data-effect=\"el.remove()\">window.location = ")?;
        write_json_value(&url, f)?;
        writeln!(f, ";</script>")?;
        writeln!(f)
    }
}

impl<R: Route> Display for Redirect<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_event(f)
    }
}

#[cfg(feature = "axum")]
impl<R: Route> IntoResponse for Redirect<R> {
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

impl SseEvent for ! {
    fn write_event(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {}
    }
}

impl SseEvent for () {
    fn write_event(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}

#[diagnostic::do_not_recommend]
impl<E: SseEvent + ?Sized> SseEvent for &E {
    fn write_event(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).write_event(f)
    }
}

#[diagnostic::do_not_recommend]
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

#[diagnostic::do_not_recommend]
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
        #[diagnostic::do_not_recommend]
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
    type Item = Result<Bytes, !>;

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
fn sse_stream_response<S>(frames: S) -> Response
where
    S: Stream<Item = Result<Bytes, !>> + Send + 'static,
{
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

#[cfg(feature = "axum")]
pub struct SseStream<S> {
    pub stream: S,
}

#[cfg(feature = "axum")]
impl<S> SseStream<S> {
    pub const fn new(stream: S) -> Self {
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
        sse_stream_response(EventFrames {
            stream: Box::pin(self.stream),
        })
    }
}

#[cfg(feature = "axum")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SseClosed;

#[cfg(feature = "axum")]
impl Display for SseClosed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SSE client disconnected")
    }
}

#[cfg(feature = "axum")]
impl std::error::Error for SseClosed {}

#[cfg(feature = "axum")]
#[derive(Clone)]
pub struct SseSink {
    tx: tokio::sync::mpsc::Sender<Bytes>,
}

#[cfg(feature = "axum")]
impl SseSink {
    pub fn send<E: SseEvent>(
        &self,
        event: E,
    ) -> impl std::future::Future<Output = Result<(), SseClosed>> + Send + '_ {
        let frame = Bytes::from(SseEvents(event).to_string());
        async move { self.tx.send(frame).await.map_err(|_| SseClosed) }
    }

    pub fn is_closed(&self) -> bool {
        self.tx.is_closed()
    }
}

#[cfg(feature = "axum")]
struct ChannelFrames {
    rx: tokio::sync::mpsc::Receiver<Bytes>,
    _abort: DropGuard<tokio::task::AbortHandle, fn(tokio::task::AbortHandle)>,
}

#[cfg(feature = "axum")]
fn abort_handle(handle: tokio::task::AbortHandle) {
    handle.abort();
}

#[cfg(feature = "axum")]
impl Stream for ChannelFrames {
    type Item = Result<Bytes, !>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        match self.rx.poll_recv(cx) {
            Poll::Ready(Some(bytes)) => Poll::Ready(Some(Ok(bytes))),
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending => Poll::Pending,
        }
    }
}

#[cfg(feature = "axum")]
pub struct AsyncSse<F> {
    pub task: F,
    pub buffer: usize,
    pub keepalive: Option<Duration>,
}

#[cfg(feature = "axum")]
impl<F> AsyncSse<F> {
    pub const fn new(task: F) -> Self {
        Self {
            task,
            buffer: 16,
            keepalive: None,
        }
    }
}

#[cfg(feature = "axum")]
impl<F, Fut> IntoResponse for AsyncSse<F>
where
    F: FnOnce(SseSink) -> Fut + Send + 'static,
    Fut: std::future::Future<Output = Result<(), SseClosed>> + Send + 'static,
{
    fn into_response(self) -> Response {
        let (tx, rx) = tokio::sync::mpsc::channel(self.buffer.max(1));
        let task = self.task;
        let keepalive = self.keepalive;
        let handle = tokio::spawn(async move {
            let sink = SseSink { tx: tx.clone() };
            match keepalive {
                Some(interval) if !interval.is_zero() => {
                    let mut work = Box::pin(task(sink));
                    let mut sleep = Box::pin(tokio::time::sleep(interval));
                    loop {
                        let tick_fired = std::future::poll_fn(|cx| {
                            if work.as_mut().poll(cx).is_ready() {
                                return Poll::Ready(false);
                            }
                            if sleep.as_mut().poll(cx).is_ready() {
                                return Poll::Ready(true);
                            }
                            Poll::Pending
                        })
                        .await;
                        if !tick_fired {
                            break;
                        }
                        if tx.send(Bytes::from_static(b": keepalive\n\n")).await.is_err() {
                            break;
                        }
                        sleep.as_mut().reset(tokio::time::Instant::now() + interval);
                    }
                }
                _ => {
                    let _ = task(sink).await;
                }
            }
        });
        let frames = ChannelFrames {
            rx,
            _abort: DropGuard::new(handle.abort_handle(), abort_handle),
        };
        sse_stream_response(frames)
    }
}

#[cfg(feature = "axum")]
pub struct WatchSse<T, F> {
    pub receiver: tokio::sync::watch::Receiver<T>,
    pub render: F,
    pub buffer: usize,
    pub keepalive: Option<Duration>,
}

#[cfg(feature = "axum")]
impl<T, F> WatchSse<T, F> {
    pub const fn new<E: SseEvent>(receiver: tokio::sync::watch::Receiver<T>, render: F) -> Self
    where
        F: Fn(&T) -> E,
    {
        Self {
            receiver,
            render,
            buffer: 16,
            keepalive: None,
        }
    }
}

#[cfg(feature = "axum")]
impl<T, F, E> IntoResponse for WatchSse<T, F>
where
    T: Send + Sync + 'static,
    F: Fn(&T) -> E + Send + 'static,
    E: SseEvent,
{
    fn into_response(self) -> Response {
        let mut rx = self.receiver;
        let render = self.render;
        AsyncSse {
            buffer: self.buffer,
            keepalive: self.keepalive,
            task: async move |sink: SseSink| {
                loop {
                    let frame = {
                        let value = rx.borrow_and_update();
                        Bytes::from(SseEvents(render(&*value)).to_string())
                    };
                    sink.tx.send(frame).await.map_err(|_| SseClosed)?;
                    if rx.changed().await.is_err() {
                        break;
                    }
                }
                Ok(())
            },
        }
        .into_response()
    }
}

#[cfg(feature = "axum")]
pub struct BroadcastSse<T, F> {
    pub receiver: tokio::sync::broadcast::Receiver<T>,
    pub render: F,
    pub buffer: usize,
    pub keepalive: Option<Duration>,
}

#[cfg(feature = "axum")]
impl<T, F> BroadcastSse<T, F> {
    pub const fn new<E: SseEvent>(
        receiver: tokio::sync::broadcast::Receiver<T>,
        render: F,
    ) -> Self
    where
        F: Fn(&T) -> E,
    {
        Self {
            receiver,
            render,
            buffer: 16,
            keepalive: None,
        }
    }
}

#[cfg(feature = "axum")]
impl<T, F, E> IntoResponse for BroadcastSse<T, F>
where
    T: Clone + Send + 'static,
    F: Fn(&T) -> E + Send + 'static,
    E: SseEvent,
{
    fn into_response(self) -> Response {
        let mut rx = self.receiver;
        let render = self.render;
        AsyncSse {
            buffer: self.buffer,
            keepalive: self.keepalive,
            task: async move |sink: SseSink| {
                loop {
                    match rx.recv().await {
                        Ok(item) => {
                            let event = render(&item);
                            sink.send(event).await?;
                        }
                        Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                    }
                }
                Ok(())
            },
        }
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
