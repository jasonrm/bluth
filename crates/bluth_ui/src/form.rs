use std::fmt;

use bluth::datastar::{AttrExpr, Event, On, attr};
use bluth::{Attrs, ClassTokens, Element, Html, SignalExpr, SignalKey};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum ControlSize {
    #[class("bui-control-sm")]
    Sm,
    #[default]
    #[class("bui-control-md")]
    Md,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub struct ControlStyle {
    pub size: ControlSize,
    #[class(true = "bui-control-full", false = "bui-control-auto")]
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

#[derive(Element)]
#[el(input, class = "bui-input")]
pub struct TextInput<A: Attrs = ()> {
    #[attr(type)]
    #[default("text")]
    pub input_type: &'static str,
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

impl<A: Attrs> TextInput<A> {
    pub const fn bound(attrs: A, placeholder: &'static str) -> Self {
        Self {
            input_type: "text",
            style: InputStyle {
                size: ControlSize::Md,
                full_width: true,
            },
            class: "",
            placeholder: Some(placeholder),
            autocomplete: None,
            disabled: false,
            attrs,
        }
    }

    pub const fn password(attrs: A, placeholder: &'static str) -> Self {
        Self {
            input_type: "password",
            style: InputStyle {
                size: ControlSize::Md,
                full_width: true,
            },
            class: "",
            placeholder: Some(placeholder),
            autocomplete: Some("off"),
            disabled: false,
            attrs,
        }
    }
}

#[derive(Element)]
#[el(input, type = "number", class = "bui-input")]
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
#[el(textarea, class = "bui-textarea")]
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
pub struct SelectOption {
    #[attr(value)]
    pub value: String,
    #[attr(selected)]
    #[default(false)]
    pub selected: bool,
    #[attr(disabled)]
    #[default(false)]
    pub disabled: bool,
    #[el]
    pub label: String,
}

#[derive(Element)]
#[el(select, class = "bui-select")]
pub struct Select<A: Attrs = ()> {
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
    pub options: Vec<SelectOption>,
}

impl<A: Attrs> Select<A> {
    pub const fn bound(attrs: A, options: Vec<SelectOption>) -> Self {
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
#[el(label, class = "bui-checkbox")]
pub struct CheckboxField<A: Attrs = (), L: Html = String> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(input, type = "checkbox", attrs)]
    #[default(())]
    pub input: (),
    #[data]
    pub attrs: A,
    #[el(span)]
    pub label: L,
}

impl<A: Attrs> CheckboxField<A, String> {
    pub fn bound(attrs: A, label: impl Into<String>) -> Self {
        Self {
            class: "",
            input: (),
            attrs,
            label: label.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Element)]
#[el(p, class = "bui-field-hint")]
pub struct FieldHint<C: Html = String>(pub C);

#[derive(Element)]
#[el(div, class = "bui-field")]
pub struct Field<C: Html, L: Html = String, H: Html = FieldHint> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(label, class = "bui-field-label")]
    pub label: L,
    #[el]
    pub control: C,
    #[el]
    #[default(None)]
    pub hint: Option<H>,
}

impl<C: Html> Field<C, String, FieldHint> {
    pub fn labeled(label: impl Into<String>, control: C) -> Self {
        Self {
            class: "",
            label: label.into(),
            control,
            hint: None,
        }
    }
}

#[derive(Element)]
#[el(div, class = "bui-subpanel")]
pub struct SubPanel<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub body: C,
}

#[derive(Element)]
#[el(div, class = "bui-slider-row")]
pub struct SliderInput<S: Attrs, N: Attrs> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(input, type = "range", min = min, max = slider_max, step = step, class = "bui-slider-range", slider_attrs)]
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
                class: "bui-slider-number",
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
                class: "bui-slider-number",
                disabled: false,
                attrs: number_attrs,
            },
        }
    }
}
