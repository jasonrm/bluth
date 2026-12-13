use crate::{AriaBool, BorrowedAction};
use std::fmt;
use std::time::Duration;

use bluth::datastar::{Event, IntoAction, On, attr, bind, indicator, text};
use bluth::{AttrValue, Attrs, ClassTokens, Element, Html, SignalExpr, SignalKey};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum ControlSize {
    #[class("bui-sm py-1 px-2.5 text-bui-xs")]
    Sm,
    #[default]
    #[class("bui-md py-1 px-3 text-bui-sm")]
    Md,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class(
    "bui-control bui-focus flex rounded-bui-sm border border-solid border-bui-control bg-bui-surface-solid \
    text-bui-fg bui-input-transition disabled:cursor-not-allowed disabled:opacity-50"
)]
pub struct ControlStyle {
    pub size: ControlSize,
    #[class(true = "w-full", false = "w-auto")]
    pub full_width: bool,
}

impl Default for ControlStyle {
    fn default() -> Self {
        Self {
            size: ControlSize::Md,
            full_width: true,
        }
    }
}

/// Submit signals through a typed action. Native constraint validation and
/// Enter still work. An optional indicator guards the whole form, not a button.
#[derive(Element)]
#[el(form, class = "bui-form", On { prevent: true, ..On::new(Event::Submit, Submission(action)) },
    pending.map(indicator), pending.map(|key| attr("aria-busy", AriaBool(key))))]
pub struct Form<R: IntoAction, C: Html> {
    #[data]
    pub action: R,
    #[data]
    #[default(None)]
    pub pending: Option<SignalKey<bool>>,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub content: C,
}

struct Submission<'a, R>(&'a R);

impl<R: IntoAction> IntoAction for Submission<'_, R> {
    fn write_action(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("if (el.getAttribute('aria-busy') !== 'true') { ")?;
        self.0.write_action(f)?;
        f.write_str(" }")
    }
}

/// A live search is a binding and a debounced request, not a second form.
#[derive(Element)]
#[el(input, type = "search", bind(*query), aria-label = label,
    On { debounce: Some(*debounce), ..On::new(Event::Input, BorrowedAction(action)) })]
pub struct SearchField<R: IntoAction> {
    #[data]
    pub label: &'static str,
    #[data]
    pub query: SignalKey<String>,
    #[data]
    pub action: R,
    #[data]
    #[default(Duration::from_millis(200))]
    pub debounce: Duration,
    #[attr(placeholder)]
    #[default(None)]
    pub placeholder: Option<&'static str>,
    #[attr(class)]
    #[default]
    pub style: ControlStyle,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
}

/// Text-like controls share binding and validation behavior.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum InputKind {
    #[default]
    Text,
    Email,
    Password,
    Search,
    Tel,
    Url,
}

impl AttrValue for InputKind {
    fn write_attr(&self, name: &dyn fmt::Display, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text => "text",
            Self::Email => "email",
            Self::Password => "password",
            Self::Search => "search",
            Self::Tel => "tel",
            Self::Url => "url",
        }
        .write_attr(name, f)
    }
}

#[derive(Element)]
#[el(input, bind(*value), class = "placeholder:[color:var(--bui-fg-subtle)]")]
pub struct TextInput<A: Attrs = ()> {
    #[data]
    pub value: SignalKey<String>,
    #[attr(type)]
    #[default]
    pub kind: InputKind,
    #[attr(class)]
    #[default]
    pub style: ControlStyle,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[attr(placeholder)]
    #[default(None)]
    pub placeholder: Option<&'static str>,
    #[attr(autocomplete)]
    #[default(None)]
    pub autocomplete: Option<&'static str>,
    #[attr(disabled)]
    #[default(false)]
    pub disabled: bool,
    #[attr]
    #[default(())]
    pub attrs: A,
}

/// The error signal also names the unique live feedback element.
#[derive(Element)]
#[el(label, class = "flex flex-col gap-1.5")]
pub struct ValidatedField<L: Html, R: IntoAction> {
    #[el(span, id = format_args!("{}-label", error.name), class = "text-bui-xs font-medium text-bui-muted")]
    pub label: L,
    #[data]
    pub value: SignalKey<String>,
    #[data]
    pub error: SignalKey<String>,
    #[data]
    pub action: R,
    #[data]
    #[default(Duration::from_millis(300))]
    pub debounce: Duration,
    #[data]
    #[default]
    pub kind: InputKind,
    #[data]
    #[default(None)]
    pub placeholder: Option<&'static str>,
    #[data]
    #[default]
    pub style: ControlStyle,
    #[el(input, type = kind, class = style, placeholder = placeholder,
        aria-labelledby = format_args!("{}-label", error.name),
        aria-describedby = error.name, bind(*value),
        attr("aria-invalid", Invalid(*error)),
        On { debounce: Some(*debounce), ..On::new(Event::Input, BorrowedAction(action)) }
    )]
    pub input: (),
    #[el(span, id = error.name, role = "status", class = "text-bui-xs text-bui-danger-fg empty:hidden", text(*error))]
    pub feedback: (),
}

struct Invalid(SignalKey<String>);

impl SignalExpr for Invalid {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "String(Boolean(${}))", self.0.name)
    }
}

#[derive(Element)]
#[el(
    input,
    type = "number", bind(*value),
    class = "placeholder:[color:var(--bui-fg-subtle)]"
)]
pub struct NumberInput<N: AttrValue, A: Attrs = ()> {
    #[data]
    pub value: SignalKey<N>,
    #[attr(min)]
    #[default(None)]
    pub min: Option<N>,
    #[attr(max)]
    #[default(None)]
    pub max: Option<N>,
    #[attr(step)]
    #[default(None)]
    pub step: Option<N>,
    #[attr(placeholder)]
    #[default(None)]
    pub placeholder: Option<&'static str>,
    #[attr(class)]
    #[default]
    pub style: ControlStyle,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[attr(disabled)]
    #[default(false)]
    pub disabled: bool,
    #[attr]
    #[default(())]
    pub attrs: A,
}

#[derive(Element)]
#[el(
    textarea, bind(*value),
    class = "bui-control bui-focus flex rounded-bui-sm border border-solid \
    border-bui-control bg-bui-surface-solid text-bui-fg bui-input-transition \
    placeholder:[color:var(--bui-fg-subtle)] disabled:cursor-not-allowed disabled:opacity-50 \
    min-h-[4.75rem] w-full py-2 px-3 text-bui-sm resize-y"
)]
pub struct Textarea<A: Attrs = ()> {
    #[data]
    pub value: SignalKey<String>,
    #[attr(rows)]
    #[default(3u32)]
    pub rows: u32,
    #[attr(placeholder)]
    #[default(None)]
    pub placeholder: Option<&'static str>,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[attr(disabled)]
    #[default(false)]
    pub disabled: bool,
    #[attr]
    #[default(())]
    pub attrs: A,
}

#[derive(Debug, Clone, PartialEq, Eq, Element)]
#[el(option)]
pub struct SelectOption<V: AttrValue, L: Html> {
    #[attr(value)]
    pub value: V,
    #[attr(disabled)]
    #[default(false)]
    pub disabled: bool,
    #[el]
    pub label: L,
}

#[derive(Element)]
#[el(select, bind(*value), class = "bui-select")]
pub struct Select<O: Html, A: Attrs = ()> {
    #[data]
    pub value: SignalKey<String>,
    #[attr(id)]
    #[default(None)]
    pub id: Option<&'static str>,
    #[attr(name)]
    #[default(None)]
    pub name: Option<&'static str>,
    #[attr(class)]
    #[default]
    pub style: ControlStyle,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[attr(disabled)]
    #[default(false)]
    pub disabled: bool,
    #[attr]
    #[default(())]
    pub attrs: A,
    #[el]
    pub options: O,
}

/// A native checkbox and its full clickable label. `class` styles the label,
/// `attrs` extends the input, and `label` is non-interactive phrasing content.
/// The direct children are always the input and its adjacent content span.
///
/// ```
/// use bluth::{SignalKey, attr};
/// use bluth_ui::CheckboxField;
/// let charts = CheckboxField {
///     class: "report-option",
///     ..CheckboxField::from((SignalKey::new("charts"), "Include charts", attr::name("charts")))
/// };
/// assert!(charts.to_string().contains("name=\"charts\""));
/// ```
#[derive(Element)]
#[el(label, class = "bui-checkbox bui-xs")]
pub struct CheckboxField<L: Html = &'static str, A: Attrs = ()> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[data]
    pub value: SignalKey<bool>,
    #[data]
    #[default(false)]
    pub disabled: bool,
    #[data]
    #[default(())]
    pub attrs: A,
    #[el(input, type = "checkbox", bind(*value), disabled = *disabled, attrs)]
    pub input: (),
    #[el(span)]
    pub label: L,
}

#[derive(Debug, Clone, PartialEq, Eq, Element)]
#[el(span, class = "m-0 text-bui-xs text-bui-subtle")]
pub struct FieldHint<C: Html = &'static str>(pub C);

#[derive(Element)]
#[el(label, class = "flex flex-col gap-1.5")]
pub struct Field<C: Html, L: Html = String, H: Html = FieldHint> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(
        span,
        class = "flex items-center justify-between gap-2 text-bui-xs font-medium text-bui-muted"
    )]
    pub label: L,
    #[el]
    pub control: C,
    #[el]
    #[default(None)]
    pub hint: Option<H>,
}

#[derive(Element)]
#[el(
    div,
    class = "flex flex-col gap-3 rounded-bui-md border border-solid border-bui \
    bg-bui-surface-muted p-3"
)]
pub struct SubPanel<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub body: C,
}

#[derive(Element)]
#[el(div, class = "flex flex-wrap items-center gap-x-2.5 gap-y-1.5 min-w-0")]
pub struct SliderInput {
    #[el(span, class = "w-full text-bui-xs font-medium text-bui-muted")]
    pub label: &'static str,
    #[data]
    pub value: SignalKey<i64>,
    #[data]
    pub min: i64,
    #[data]
    pub max: i64,
    /// Optionally restrict the range thumb without restricting typed numbers.
    #[data]
    #[default(None)]
    pub slider_max: Option<i64>,
    #[data]
    #[default(1)]
    pub step: i64,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(input, type = "range", min = min, max = slider_max.unwrap_or(*max), step = step,
        aria-label = self.label, class = "flex-auto min-w-0 [accent-color:var(--bui-primary)] \
        h-6 [min-height:var(--bui-touch,0px)] bui-focus cursor-pointer",
        bluth::datastar::effect(RangeValue(*value)), On::new(Event::Input, RangeValue(*value)))]
    pub slider: (),
    #[el(input, type = "number", min = min, max = max, step = step,
        aria-label = self.label, bind(*value),
        class = ControlStyle { size: ControlSize::Md, full_width: false },
        class = "bui-slider-number shrink-0 text-center font-bui-mono [font-variant-numeric:tabular-nums]")]
    pub number: (),
}

struct RangeValue(SignalKey<i64>);

// Set the property rather than its default attribute: the browser clamps
// the thumb even after it has been dragged, without changing the typed value.
impl SignalExpr for RangeValue {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "el.value = ${}", self.0.name)
    }
}

impl IntoAction for RangeValue {
    fn write_action(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${} = el.valueAsNumber", self.0.name)
    }
}
