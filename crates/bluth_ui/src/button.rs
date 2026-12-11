use std::fmt;

use bluth::datastar::{AttrExpr, Event, On, attr};
use bluth::{AttrValue, Attrs, ClassTokens, Element, Html, SignalExpr, SignalKey, Toggle};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum ButtonVariant {
    #[default]
    #[class("bui-btn-primary")]
    Primary,
    #[class("bui-btn-secondary")]
    Secondary,
    #[class("bui-btn-outline")]
    Outline,
    #[class("bui-btn-ghost")]
    Ghost,
    #[class("bui-btn-destructive")]
    Destructive,
    #[class("bui-btn-destructive-outline")]
    DestructiveOutline,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum ButtonSize {
    #[class("bui-btn-xs")]
    Xs,
    #[class("bui-btn-sm")]
    Sm,
    #[default]
    #[class("bui-btn-md")]
    Md,
    #[class("bui-btn-lg")]
    Lg,
    #[class("bui-btn-icon")]
    Icon,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class("bui-btn")]
pub struct ButtonStyle {
    pub variant: ButtonVariant,
    pub size: ButtonSize,
    #[class(true = "bui-disabled")]
    pub disabled: bool,
}

#[derive(Element)]
#[el(button, type = "button")]
pub struct Button<C: Html = &'static str, A: Attrs = ()> {
    #[attr(class)]
    #[default]
    pub style: ButtonStyle,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[attr(disabled)]
    #[default(false)]
    pub disabled: bool,
    #[attr(title)]
    #[default(None)]
    pub title: Option<&'static str>,
    #[attr]
    #[default(())]
    pub attrs: A,
    #[el]
    pub label: C,
}

impl<C: Html, A: Attrs> Button<C, A> {
    pub const fn action(attrs: A, label: C) -> Self {
        Self {
            style: ButtonStyle {
                variant: ButtonVariant::Primary,
                size: ButtonSize::Md,
                disabled: false,
            },
            class: "",
            disabled: false,
            title: None,
            attrs,
            label,
        }
    }
}

#[derive(Element)]
#[el(button, type = "submit")]
pub struct SubmitButton<C: Html = &'static str, A: Attrs = ()> {
    #[attr(class)]
    #[default]
    pub style: ButtonStyle,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[attr(disabled)]
    #[default(false)]
    pub disabled: bool,
    #[attr(title)]
    #[default(None)]
    pub title: Option<&'static str>,
    #[attr]
    #[default(())]
    pub attrs: A,
    #[el]
    pub label: C,
}

impl<C: Html, A: Attrs> SubmitButton<C, A> {
    pub const fn action(attrs: A, label: C) -> Self {
        Self {
            style: ButtonStyle {
                variant: ButtonVariant::Primary,
                size: ButtonSize::Md,
                disabled: false,
            },
            class: "",
            disabled: false,
            title: None,
            attrs,
            label,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum TextLinkSize {
    #[class("bui-link-xs")]
    Xs,
    #[default]
    #[class("bui-link-sm")]
    Sm,
    #[class("bui-link-md")]
    Md,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class("bui-link")]
pub struct TextLinkStyle {
    pub size: TextLinkSize,
}

#[derive(Element)]
#[el(a)]
pub struct TextLink<H: AttrValue, C: Html = &'static str, A: Attrs = ()> {
    #[attr(href)]
    pub href: H,
    #[attr(class)]
    #[default]
    pub style: TextLinkStyle,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[attr(title)]
    #[default(None)]
    pub title: Option<&'static str>,
    #[attr]
    #[default(())]
    pub attrs: A,
    #[el]
    pub label: C,
}

#[derive(Element)]
#[el(a)]
pub struct ButtonLink<H: AttrValue, C: Html = &'static str, A: Attrs = ()> {
    #[attr(href)]
    pub href: H,
    #[attr(class)]
    #[default(ButtonStyle { variant: ButtonVariant::Outline, size: ButtonSize::Sm, disabled: false })]
    pub style: ButtonStyle,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[attr(title)]
    #[default(None)]
    pub title: Option<&'static str>,
    #[attr]
    #[default(())]
    pub attrs: A,
    #[el]
    pub label: C,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AriaBool(pub SignalKey<bool>);

impl SignalExpr for AriaBool {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "String(${})", self.0.name)
    }
}

impl fmt::Display for AriaBool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

pub type SignalSwitchAttrs = (AttrExpr<AriaBool>, On<Toggle>);

#[derive(Element)]
#[el(button, type = "button", role = "switch", class = "bui-switch")]
pub struct Switch<C: Html = &'static str, A: Attrs = SignalSwitchAttrs> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[attr]
    pub attrs: A,
    #[el]
    pub label: C,
}

impl<C: Html> Switch<C, SignalSwitchAttrs> {
    pub const fn signal(key: SignalKey<bool>, label: C) -> Self {
        Self {
            class: "",
            attrs: (
                attr("aria-checked", AriaBool(key)),
                On::new(Event::Click, Toggle(key)),
            ),
            label,
        }
    }
}
