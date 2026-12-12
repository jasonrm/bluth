use crate::BorrowedAction;
use std::fmt;
use std::time::Duration;

use bluth::datastar::{AttrExpr, Event, IntoAction, On, attr, bind, text};
use bluth::{AttrValue, Attrs, ClassTokens, Element, Html, SignalExpr, SignalKey};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum ControlSize {
    #[class("h-8 py-1 px-2.5 text-bui-xs")]
    Sm,
    #[default]
    #[class("h-9 py-1 px-3 text-bui-sm")]
    Md,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class(
    "bui-control bui-focus flex rounded-bui-sm border border-solid border-bui bg-bui-bg \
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

pub type InputStyle = ControlStyle;
pub type SelectStyle = ControlStyle;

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
    pub style: InputStyle,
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
    #[el(span, class = "text-bui-xs font-medium text-bui-muted")]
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
    type = "number",
    class = "placeholder:[color:var(--bui-fg-subtle)]"
)]
pub struct NumberInput<A: Attrs = ()> {
    #[attr(min)]
    #[default(None)]
    pub min: Option<&'static str>,
    #[attr(max)]
    #[default(None)]
    pub max: Option<&'static str>,
    #[attr(step)]
    #[default(None)]
    pub step: Option<&'static str>,
    #[attr(placeholder)]
    #[default(None)]
    pub placeholder: Option<&'static str>,
    #[attr(class)]
    #[default]
    pub style: InputStyle,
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

impl<A: Attrs> NumberInput<A> {
    pub const fn bound(attrs: A, placeholder: &'static str) -> Self {
        Self {
            min: None,
            max: None,
            step: None,
            placeholder: Some(placeholder),
            style: InputStyle {
                size: ControlSize::Md,
                full_width: true,
            },
            class: "",
            disabled: false,
            attrs,
        }
    }
}

#[derive(Element)]
#[el(
    textarea,
    class = "bui-control bui-focus flex rounded-bui-sm border border-solid \
    border-bui bg-bui-bg text-bui-fg bui-input-transition \
    placeholder:[color:var(--bui-fg-subtle)] disabled:cursor-not-allowed disabled:opacity-50 \
    min-h-[4.75rem] w-full py-2 px-3 text-bui-sm resize-y"
)]
pub struct Textarea<A: Attrs = ()> {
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

impl<A: Attrs> Textarea<A> {
    pub const fn bound(attrs: A, rows: u32, placeholder: &'static str) -> Self {
        Self {
            rows,
            placeholder: Some(placeholder),
            class: "",
            disabled: false,
            attrs,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Element)]
#[el(option)]
pub struct SelectOption<V: AttrValue, L: Html> {
    #[attr(value)]
    pub value: V,
    #[attr(selected)]
    #[default(false)]
    pub selected: bool,
    #[attr(disabled)]
    #[default(false)]
    pub disabled: bool,
    #[el]
    pub label: L,
}

#[derive(Element)]
#[el(select, class = "bui-select")]
pub struct Select<O: Html, A: Attrs = ()> {
    #[attr(id)]
    #[default(None)]
    pub id: Option<&'static str>,
    #[attr(name)]
    #[default(None)]
    pub name: Option<&'static str>,
    #[attr(class)]
    #[default]
    pub style: SelectStyle,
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

impl<O: Html, A: Attrs> Select<O, A> {
    pub const fn bound(attrs: A, options: O) -> Self {
        Self {
            id: None,
            name: None,
            style: SelectStyle {
                size: ControlSize::Md,
                full_width: true,
            },
            class: "",
            disabled: false,
            attrs,
            options,
        }
    }
}

#[derive(Element)]
#[el(
    label,
    class = "bui-checkbox inline-flex items-center gap-2 text-bui-xs text-bui-muted \
    cursor-pointer select-none"
)]
pub struct CheckboxField<L: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(input, type = "checkbox", bind(*value))]
    #[default(())]
    pub input: (),
    #[data]
    pub value: SignalKey<bool>,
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
#[el(div, class = "flex items-center gap-2.5 h-9")]
pub struct SliderInput<S: Attrs, N: Attrs> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(input, type = "range", min = min, max = slider_max, step = step, class = "flex-auto min-w-0 \
        [accent-color:var(--bui-primary)] h-1.5 rounded-full bg-bui-border cursor-pointer", slider_attrs)]
    #[default(())]
    pub slider: (),
    #[data]
    pub min: &'static str,
    #[data]
    pub slider_max: &'static str,
    #[data]
    pub step: &'static str,
    #[data]
    pub slider_attrs: S,
    #[el]
    pub number: NumberInput<N>,
}

impl<A: Attrs + Clone> SliderInput<A, A> {
    pub fn bound(min: &'static str, max: &'static str, step: &'static str, attrs: A) -> Self {
        Self {
            class: "",
            slider: (),
            min,
            slider_max: max,
            step,
            slider_attrs: attrs.clone(),
            number: NumberInput {
                min: Some(min),
                max: Some(max),
                step: Some(step),
                placeholder: None,
                style: InputStyle {
                    size: ControlSize::Md,
                    full_width: false,
                },
                class: "bui-slider-number shrink-0 text-center font-bui-mono [font-variant-numeric:tabular-nums]",
                disabled: false,
                attrs,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClampExpr {
    pub signal: &'static str,
    pub min: &'static str,
    pub max: &'static str,
}

impl SignalExpr for ClampExpr {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Math.min({max}, Math.max({min}, Number(${sig}) || {min}))",
            max = self.max,
            min = self.min,
            sig = self.signal,
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssignInputValue {
    pub signal: &'static str,
}

impl bluth::datastar::IntoAction for AssignInputValue {
    fn write_action(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${} = el.value", self.signal)
    }
}

pub type ClampedSliderInput<N> = SliderInput<(AttrExpr<ClampExpr>, On<AssignInputValue>), N>;

impl<N: Attrs> ClampedSliderInput<N> {
    pub const fn clamped<T>(
        min: &'static str,
        slider_max: &'static str,
        input_max: &'static str,
        step: &'static str,
        signal: SignalKey<T>,
        number_attrs: N,
    ) -> Self {
        Self {
            class: "",
            slider: (),
            min,
            slider_max,
            step,
            slider_attrs: (
                attr(
                    "value",
                    ClampExpr {
                        signal: signal.name,
                        min,
                        max: slider_max,
                    },
                ),
                On::new(
                    Event::Input,
                    AssignInputValue {
                        signal: signal.name,
                    },
                ),
            ),
            number: NumberInput {
                min: Some(min),
                max: Some(input_max),
                step: Some(step),
                placeholder: None,
                style: InputStyle {
                    size: ControlSize::Md,
                    full_width: false,
                },
                class: "bui-slider-number shrink-0 text-center font-bui-mono [font-variant-numeric:tabular-nums]",
                disabled: false,
                attrs: number_attrs,
            },
        }
    }
}
