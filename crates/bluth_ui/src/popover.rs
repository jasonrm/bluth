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
    #[class("bui-popover-start")]
    Start,
    #[class("bui-popover-end")]
    End,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class("bui-popover-panel")]
pub struct PopoverPanelStyle {
    pub align: PopoverAlign,
}

#[derive(Element)]
#[el(div, class = "bui-popover")]
pub struct Popover<T: Html, P: Html, A: Attrs = PopoverDismissAttrs, PA: Attrs = Show<SignalKey<bool>>> {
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
#[el(div, class = "bui-menu", role = "menu")]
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
    #[class("bui-menu-item-default")]
    Default,
    #[class("bui-menu-item-destructive")]
    Destructive,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class("bui-menu-item")]
pub struct MenuItemStyle {
    pub variant: MenuItemVariant,
    #[class(true = "bui-disabled")]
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
#[el(div, class = "bui-menu-label")]
pub struct MenuLabel<C: Html = &'static str>(pub C);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Element)]
#[el(div, class = "bui-menu-sep", role = "separator")]
pub struct MenuSeparator;
