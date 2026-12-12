use bluth::datastar::{Event, IntoAction, On, PatchElements, Target};
use bluth::{Attrs, ClassTokens, Element, Html};

use crate::modal::BackdropDismiss;

#[derive(Element)]
#[el(div, target, class = "empty:hidden")]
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
#[el(
    div,
    class = "fixed inset-0 [z-index:65] [background:rgba(0,0,0,0.65)] \
    [backdrop-filter:blur(4px)] flex items-start justify-center pt-[min(14vh,6rem)] px-4 pb-4"
)]
pub struct CommandDialog<C: Html, A: Attrs = ()> {
    #[attr]
    #[default(())]
    pub backdrop_attrs: A,
    #[attr(class)]
    #[default("")]
    pub backdrop_class: &'static str,
    #[el(div, class = "w-full max-w-[36rem] max-h-[70vh] flex flex-col rounded-bui-lg border \
        border-solid border-bui bg-bui-surface-solid text-bui-fg \
        [box-shadow:0_24px_64px_rgba(0,0,0,0.65)] overflow-hidden", role = "dialog", aria-modal = "true")]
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
#[el(div, class = "flex items-center bui-border-b py-0 px-3.5")]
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
        class = "w-full h-11 [border:0] [background:transparent] text-bui-fg \
            [font-family:inherit] text-bui-sm focus:[outline:none] \
            placeholder:[color:var(--bui-fg-subtle)]",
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
#[el(
    div,
    class = "flex-auto overflow-y-auto p-1.5 flex flex-col gap-1",
    role = "listbox"
)]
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
#[el(div, class = "flex flex-col gap-0.5", role = "group")]
pub struct CommandGroup<C: Html> {
    #[el(
        div,
        class = "pt-1.5 px-2 pb-1 text-bui-xxs font-semibold uppercase tracking-[0.05em] \
        text-bui-subtle"
    )]
    pub heading: &'static str,
    #[el]
    pub items: C,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class(
    "flex items-center justify-between gap-2 w-full [border:0] rounded-bui-sm py-2 px-2.5 \
    text-bui-fg [font-family:inherit] text-bui-sm text-left cursor-pointer \
    hover:[outline:none] focus-visible:[outline:none] hover:[background:var(--bui-secondary)] \
    focus-visible:[background:var(--bui-secondary)]"
)]
pub struct CommandItemStyle {
    #[class(true = "[outline:none] bg-bui-secondary", false = "[background:transparent]")]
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
#[el(
    p,
    class = "m-0 py-6 px-4 text-center text-bui-compact text-bui-subtle"
)]
pub struct CommandEmpty<C: Html = &'static str>(pub C);
