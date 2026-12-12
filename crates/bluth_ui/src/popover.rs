use std::fmt;

use bluth::datastar::{Event, IntoAction, On, Show, show};
use bluth::{Assign, Attrs, ClassTokens, Element, Html, SignalKey};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EscapeClose(pub SignalKey<bool>);

impl IntoAction for EscapeClose {
    fn write_action(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "if (evt.key === 'Escape') ${} = false", self.0.name)
    }
}

pub type PopoverDismissAttrs = (On<Assign<bool, bool>>, On<EscapeClose>);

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

#[derive(Element)]
#[el(div, class = "relative inline-flex")]
pub struct Popover<
    T: Html,
    P: Html,
    A: Attrs = PopoverDismissAttrs,
    PA: Attrs = Show<SignalKey<bool>>,
> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[attr]
    pub attrs: A,
    #[el]
    pub trigger: T,
    #[data]
    #[default(PopoverPanelStyle::default())]
    pub panel_style: PopoverPanelStyle,
    #[data]
    #[default("")]
    pub panel_class: &'static str,
    #[data]
    pub panel_attrs: PA,
    #[el(div, class = panel_style, class = panel_class, panel_attrs)]
    pub panel: P,
}

impl<T: Html, P: Html> Popover<T, P, PopoverDismissAttrs, Show<SignalKey<bool>>> {
    pub const fn signal(key: SignalKey<bool>, trigger: T, panel: P) -> Self {
        Self {
            class: "",
            attrs: (
                On {
                    outside: true,
                    ..On::new(Event::Click, Assign(key, false))
                },
                On {
                    window: true,
                    ..On::new(Event::Keydown, EscapeClose(key))
                },
            ),
            trigger,
            panel_style: PopoverPanelStyle {
                align: PopoverAlign::Start,
            },
            panel_class: "",
            panel_attrs: show(key),
            panel,
        }
    }
}

#[derive(Element)]
#[el(div, class = "flex flex-col gap-0.5 min-w-[11rem]", role = "menu")]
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
    cursor-pointer bui-color-transition bui-hover-outline-none bui-focus-visible-outline-none"
)]
pub struct MenuItemStyle {
    pub variant: MenuItemVariant,
    #[class(true = "opacity-50 pointer-events-none")]
    pub disabled: bool,
}

#[derive(Element)]
#[el(button, type = "button", role = "menuitem")]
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

impl<C: Html, A: Attrs> MenuItem<C, A> {
    pub const fn action(attrs: A, label: C) -> Self {
        Self {
            style: MenuItemStyle {
                variant: MenuItemVariant::Default,
                disabled: false,
            },
            class: "",
            disabled: false,
            attrs,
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
