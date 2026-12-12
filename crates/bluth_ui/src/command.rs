use bluth::datastar::{Event, IntoAction, On, PatchElements, Target};
use bluth::{Attrs, ClassTokens, Element, Html};

use crate::modal::BackdropDismiss;

#[derive(Element)]
#[el(div, target, class = "bui-command-host")]
pub struct CommandHost<D: Html = ()> {
    #[data]
    pub target: Target,
    #[el]
    #[default(None)]
    pub dialog: Option<D>,
}

impl CommandHost<()> {
    pub const fn close(target: Target) -> PatchElements<Self> {
        PatchElements::new(Self {
            target,
            dialog: None,
        })
    }
}

#[derive(Element)]
#[el(div, class = "bui-command-backdrop")]
pub struct CommandDialog<C: Html, A: Attrs = ()> {
    #[attr]
    #[default(())]
    pub backdrop_attrs: A,
    #[attr(class)]
    #[default("")]
    pub backdrop_class: &'static str,
    #[el(div, class = "bui-command-dialog", role = "dialog", aria-modal = "true")]
    pub content: C,
}

impl<C: Html, R: IntoAction> CommandDialog<C, On<BackdropDismiss<R>>> {
    pub const fn dismissible(on_close: R, content: C) -> Self {
        Self {
            backdrop_attrs: On::new(Event::Click, BackdropDismiss(on_close)),
            backdrop_class: "",
            content,
        }
    }
}

#[derive(Element)]
#[el(div, class = "bui-command-input-wrap")]
pub struct CommandInput<A: Attrs = ()> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[data]
    #[default(None)]
    pub placeholder: Option<&'static str>,
    #[data]
    #[default(true)]
    pub autofocus: bool,
    #[data]
    #[default(())]
    pub attrs: A,
    #[el(
        input,
        type = "search",
        class = "bui-command-input",
        autocomplete = "off",
        spellcheck = "false",
        placeholder = placeholder,
        autofocus = *autofocus,
        attrs
    )]
    #[default(())]
    pub input: (),
}

impl<A: Attrs> CommandInput<A> {
    pub const fn bound(attrs: A, placeholder: &'static str) -> Self {
        Self {
            class: "",
            placeholder: Some(placeholder),
            autofocus: true,
            attrs,
            input: (),
        }
    }
}

#[derive(Element)]
#[el(div, class = "bui-command-list", role = "listbox")]
pub struct CommandList<C: Html, A: Attrs = ()> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[attr]
    #[default(())]
    pub attrs: A,
    #[el]
    pub items: C,
}

#[derive(Element)]
#[el(div, class = "bui-command-group", role = "group")]
pub struct CommandGroup<C: Html> {
    #[el(div, class = "bui-command-heading")]
    pub heading: &'static str,
    #[el]
    pub items: C,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class("bui-command-item")]
pub struct CommandItemStyle {
    #[class(true = "bui-command-item-selected")]
    pub selected: bool,
}

#[derive(Element)]
#[el(button, type = "button", role = "option")]
pub struct CommandItem<C: Html = &'static str, A: Attrs = ()> {
    #[attr(class)]
    #[default]
    pub style: CommandItemStyle,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[attr]
    #[default(())]
    pub attrs: A,
    #[el]
    pub label: C,
}

impl<C: Html, A: Attrs> CommandItem<C, A> {
    pub const fn action(attrs: A, label: C) -> Self {
        Self {
            style: CommandItemStyle { selected: false },
            class: "",
            attrs,
            label,
        }
    }
}

#[derive(Element)]
#[el(p, class = "bui-command-empty")]
pub struct CommandEmpty<C: Html = &'static str>(pub C);
