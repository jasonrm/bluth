use std::fmt;

use bluth::datastar::{AttrExpr, Event, On, attr};
use bluth::{AttrValue, Attrs, ClassTokens, Element, Html, SignalExpr, SignalKey, Toggle};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum ButtonVariant {
    #[default]
    #[class("bg-bui-primary text-bui-primary-fg border-transparent bui-hover-primary")]
    Primary,
    #[class("bg-bui-secondary text-bui-secondary-fg border-bui-strong bui-hover-secondary")]
    Secondary,
    #[class(
        "[background:transparent] text-bui-fg border-bui bui-hover-bg-secondary bui-hover-border-strong"
    )]
    Outline,
    #[class(
        "[background:transparent] text-bui-muted border-transparent bui-hover-bg-secondary \
        bui-hover-text-fg"
    )]
    Ghost,
    #[class("bg-bui-danger text-[#fafafa] [border-color:rgba(239,68,68,0.4)] bui-hover-danger")]
    Destructive,
    #[class("bg-bui-danger-bg text-bui-danger-fg border-bui-danger bui-hover-border-danger")]
    DestructiveOutline,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum ButtonSize {
    #[class("h-7 py-0 px-2 text-bui-xs gap-1")]
    Xs,
    #[class("h-8 py-0 px-2.5 text-bui-xs gap-1.5")]
    Sm,
    #[default]
    #[class("h-9 py-0 px-3.5 text-bui-sm gap-2")]
    Md,
    #[class("h-10 py-0 px-5 text-bui-sm gap-2")]
    Lg,
    #[class("h-8 w-8 p-0")]
    Icon,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class(
    "bui-control inline-flex items-center justify-center whitespace-nowrap rounded-bui-sm \
    border border-solid font-medium no-underline select-none bui-button-transition bui-focus"
)]
pub struct ButtonStyle {
    pub variant: ButtonVariant,
    pub size: ButtonSize,
    #[class(true = "opacity-50 pointer-events-none cursor-not-allowed", false = "cursor-pointer")]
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
    #[class("text-bui-xs")]
    Xs,
    #[default]
    #[class("text-bui-xs")]
    Sm,
    #[class("text-bui-sm")]
    Md,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class(
    "inline-flex items-center gap-1 whitespace-nowrap font-medium text-bui-muted underline \
    [text-decoration-color:var(--bui-border-strong)] underline-offset-4 rounded-[0.125rem] \
    cursor-pointer bui-link-transition hover:[color:var(--bui-fg)] \
    hover:[text-decoration-color:var(--bui-fg-muted)]"
)]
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
#[el(
    button,
    type = "button",
    role = "switch",
    class = "bui-switch bui-control inline-flex \
    items-center gap-1.5 min-h-7 p-0 [border:0] [background:transparent] text-bui-muted \
    text-bui-xs cursor-pointer"
)]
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
