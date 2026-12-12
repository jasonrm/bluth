use bluth::datastar::{Event, IntoAction, On, bind};
use bluth::{Attrs, ClassTokens, Element, Html, SignalKey};

#[derive(Element)]
#[el(
    div,
    class = "mx-auto mt-[min(14vh,6rem)] w-[calc(100%_-_2rem)] max-w-[36rem] max-h-[70vh] flex flex-col rounded-bui-lg border \
        border-solid border-bui bg-bui-surface-solid text-bui-fg \
        [box-shadow:0_24px_64px_rgba(0,0,0,0.65)] overflow-hidden"
)]
pub struct CommandPanel<C: Html>(pub C);

#[derive(Element)]
#[el(div, class = "flex items-center bui-border-b py-0 px-3.5")]
pub struct CommandInput<A: Attrs = ()> {
    #[data]
    pub query: SignalKey<String>,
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
        bind(*query), attrs
    )]
    #[default(())]
    pub input: (),
}

#[derive(Element)]
#[el(
    div,
    class = "flex-auto overflow-y-auto p-1.5 flex flex-col gap-1",
    role = "group"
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
#[el(button, type = "button")]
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

impl<C: Html, R: IntoAction> CommandItem<C, On<R>> {
    pub const fn action(action: R, label: C) -> Self {
        Self {
            style: CommandItemStyle { selected: false },
            class: "",
            attrs: On::new(Event::Click, action),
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
