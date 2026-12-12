use crate::{AriaBool, ButtonSize, ButtonVariant};
use std::fmt;

use bluth::datastar::{Event, IntoAction, On, attr, show};
use bluth::{Assign, Attrs, ClassTokens, Element, Html, SignalKey, Toggle};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct EscapeClose(pub SignalKey<bool>);

impl IntoAction for EscapeClose {
    fn write_action(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "if (evt.key === 'Escape' && ${0}) {{ evt.preventDefault(); evt.stopPropagation(); ${0} = false; el.firstElementChild.focus() }}",
            self.0.name
        )
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum PopoverAlign {
    #[default]
    #[class("left-0")]
    Start,
    #[class("right-0")]
    End,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class(
    "absolute [top:calc(100%_+_0.375rem)] [z-index:45] min-w-[12rem] rounded-bui-md border \
    border-solid border-bui bg-bui-surface-solid text-bui-fg \
    [box-shadow:0_12px_32px_rgba(0,0,0,0.38)] p-1.5"
)]
pub struct PopoverPanelStyle {
    pub align: PopoverAlign,
}

/// A disclosure button and a panel. Supply a unique boolean key per instance.
/// The trigger is the button's content, not another interactive element.
#[derive(Element)]
#[el(div, class = "relative inline-flex",
    On { outside: true, ..On::new(Event::Click, Assign(*open, false)) },
    On::new(Event::Keydown, EscapeClose(*open))
)]
pub struct Popover<T: Html, P: Html> {
    #[data]
    pub open: SignalKey<bool>,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[data]
    #[default(ButtonVariant::Outline)]
    pub variant: ButtonVariant,
    #[data]
    #[default]
    pub size: ButtonSize,
    #[el(button, type = "button", class = ButtonVariant::BASE, class = variant, class = size,
        aria-controls = open.name, attr("aria-expanded", AriaBool(*open)),
        On::new(Event::Click, Toggle(*open)))]
    pub trigger: T,
    #[data]
    #[default]
    pub panel_style: PopoverPanelStyle,
    #[data]
    #[default("")]
    pub panel_class: &'static str,
    #[el(div, id = open.name, class = panel_style, class = panel_class, style = "display:none", show(*open))]
    pub panel: P,
}

#[derive(Element)]
#[el(div, class = "flex flex-col gap-0.5 min-w-[11rem]", role = "group")]
pub struct DropdownMenu<C: Html, A: Attrs = ()> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[attr]
    #[default(())]
    pub attrs: A,
    #[el]
    pub items: C,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum MenuItemVariant {
    #[default]
    #[class("text-bui-fg bui-hover-bg-secondary bui-focus-visible-bg-secondary")]
    Default,
    #[class("text-bui-danger-fg bui-hover-bg-danger bui-focus-visible-bg-danger")]
    Destructive,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class(
    "flex items-center gap-2 w-full [border:0] rounded-bui-sm py-[0.4375rem] px-2 \
    [background:transparent] [font-family:inherit] text-bui-compact font-medium text-left \
    cursor-pointer disabled:opacity-50 disabled:pointer-events-none bui-color-transition bui-hover-outline-none bui-focus-visible-outline-none"
)]
pub struct MenuItemStyle {
    pub variant: MenuItemVariant,
}

#[derive(Element)]
#[el(button, type = "button")]
pub struct MenuItem<C: Html = &'static str, A: Attrs = ()> {
    #[attr(class)]
    #[default]
    pub style: MenuItemStyle,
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
    pub label: C,
}

impl<C: Html, R: IntoAction> MenuItem<C, On<R>> {
    pub const fn action(action: R, label: C) -> Self {
        Self {
            style: MenuItemStyle {
                variant: MenuItemVariant::Default,
            },
            class: "",
            disabled: false,
            attrs: On::new(Event::Click, action),
            label,
        }
    }
}

#[derive(Element)]
#[el(
    div,
    class = "pt-1.5 px-2 pb-1 text-bui-xxs font-semibold tracking-[0.04em] uppercase text-bui-subtle"
)]
pub struct MenuLabel<C: Html = &'static str>(pub C);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Element)]
#[el(div, class = "h-px bg-bui-border my-1 -mx-1.5", role = "separator")]
pub struct MenuSeparator;
