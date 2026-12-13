use std::fmt;

use bluth::datastar::{Event, IntoAction, On, attr, indicator};
use bluth::{AttrValue, Attrs, ClassTokens, Element, Html, SignalExpr, SignalKey, Toggle};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum ButtonVariant {
    #[default]
    #[class("bg-bui-primary text-bui-primary-fg border-transparent bui-hover-primary")]
    Primary,
    #[class("bg-bui-secondary text-bui-secondary-fg border-bui-strong bui-hover-secondary")]
    Secondary,
    #[class(
        "[background:transparent] text-bui-fg border-bui-strong bui-hover-bg-secondary bui-hover-border-strong"
    )]
    Outline,
    #[class(
        "[background:transparent] text-bui-muted border-transparent bui-hover-bg-secondary \
        bui-hover-text-fg"
    )]
    Ghost,
    #[class("bg-bui-danger [color:var(--bui-danger-contrast)] border-transparent bui-hover-danger")]
    Destructive,
    #[class("bg-bui-danger-bg text-bui-danger-fg border-bui-danger bui-hover-border-danger")]
    DestructiveOutline,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum ButtonSize {
    #[class("bui-xs py-1 px-2 text-bui-xs gap-1")]
    Xs,
    #[class("bui-sm py-1 px-2.5 text-bui-xs gap-1.5")]
    Sm,
    #[default]
    #[class("bui-md py-1 px-3.5 text-bui-sm gap-2")]
    Md,
    #[class("bui-lg py-1 px-5 text-bui-sm gap-2")]
    Lg,
    #[class("bui-sm [width:max(var(--bui-height-sm),var(--bui-touch,0px))] p-0")]
    Icon,
}

impl ButtonVariant {
    pub(crate) const BASE: &'static str = "bui-control inline-flex items-center justify-center whitespace-normal text-center [overflow-wrap:anywhere] rounded-bui-sm \
    border border-solid font-medium no-underline select-none bui-button-transition bui-focus cursor-pointer disabled:opacity-50 disabled:pointer-events-none";
}

#[derive(Element)]
#[el(button, type = "button", class = ButtonVariant::BASE, pending.as_ref().filter(|_| !self.disabled))]
pub struct Button<C: Html = &'static str, A: Attrs = ()> {
    #[data]
    #[default(None)]
    pub pending: Option<Pending>,
    #[attr(class)]
    #[default]
    pub variant: ButtonVariant,
    #[attr(class)]
    #[default]
    pub size: ButtonSize,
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

impl<C: Html, R: IntoAction> Button<C, On<R>> {
    pub const fn action(action: R, label: C) -> Self {
        Self {
            pending: None,
            variant: ButtonVariant::Primary,
            size: ButtonSize::Md,
            class: "",
            disabled: false,
            title: None,
            attrs: On::new(Event::Click, action),
            label,
        }
    }
}

/// Bind a native toggle button's pressed state and click action to one signal.
/// Use as `Button::from((label, Pressed(key)))` or directly
/// in `#[el(button, type = "button", Pressed(*key))]` for custom controls.
pub struct Pressed(pub SignalKey<bool>);

impl Attrs for Pressed {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (
            attr("aria-pressed", AriaBool(self.0)),
            On::new(Event::Click, Toggle(self.0)),
        )
            .write_attrs(f)
    }
}

/// Attach to the element initiating the request. Datastar owns the indicator's lifetime.
pub struct Pending(pub SignalKey<bool>);

impl Attrs for Pending {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // A native disabled button loses focus before showModal() can capture its opener.
        let guard = On {
            capture: true,
            ..On::new(
                Event::Click,
                bluth::RawExpr(
                    "if (el.getAttribute('aria-busy') === 'true') { evt.preventDefault(); evt.stopImmediatePropagation() }",
                ),
            )
        };
        (
            indicator(self.0),
            attr("aria-disabled", AriaBool(self.0)),
            attr("aria-busy", AriaBool(self.0)),
            guard,
        )
            .write_attrs(f)
    }
}

#[derive(Element)]
#[el(button, type = "submit", class = ButtonVariant::BASE)]
pub struct SubmitButton<C: Html = &'static str, A: Attrs = ()> {
    #[attr(class)]
    #[default]
    pub variant: ButtonVariant,
    #[attr(class)]
    #[default]
    pub size: ButtonSize,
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

#[derive(Element)]
#[el(
    a,
    class = "inline-flex items-center gap-1 whitespace-nowrap font-medium text-bui-muted underline \
    [text-decoration-color:var(--bui-border-strong)] underline-offset-4 rounded-[0.125rem] \
    cursor-pointer bui-focus bui-link-transition hover:[color:var(--bui-fg)] \
    hover:[text-decoration-color:var(--bui-fg-muted)]"
)]
pub struct TextLink<H: AttrValue, C: Html = &'static str, A: Attrs = ()> {
    #[attr(href)]
    pub href: H,
    #[attr(class)]
    #[default]
    pub size: TextLinkSize,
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
#[el(a, class = ButtonVariant::BASE)]
pub struct ButtonLink<H: AttrValue, C: Html = &'static str, A: Attrs = ()> {
    #[attr(href)]
    pub href: H,
    #[attr(class)]
    #[default(ButtonVariant::Outline)]
    pub variant: ButtonVariant,
    #[attr(class)]
    #[default(ButtonSize::Sm)]
    pub size: ButtonSize,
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

#[derive(Element)]
#[el(
    button,
    type = "button",
    role = "switch",
    attr("aria-checked", AriaBool(*key)),
    On::new(Event::Click, Toggle(*key)),
    class = "bui-switch bui-focus bui-control inline-flex \
    items-center gap-1.5 bui-xs p-0 [border:0] [background:transparent] text-bui-muted \
    text-bui-xs cursor-pointer"
)]
pub struct Switch<C: Html = &'static str> {
    #[data]
    pub key: SignalKey<bool>,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub label: C,
}
