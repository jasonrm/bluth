use bluth::{ClassTokens, Element, Html};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum SheetSide {
    #[class("mr-auto [border-right:1px_solid_var(--bui-border)]")]
    Left,
    #[default]
    #[class("ml-auto [border-left:1px_solid_var(--bui-border)]")]
    Right,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum SheetSize {
    #[class("w-[min(22rem,100vw)]")]
    Sm,
    #[default]
    #[class("w-[min(32rem,100vw)]")]
    Md,
    #[class("w-[min(44rem,100vw)]")]
    Lg,
    #[class("w-screen")]
    Full,
}

#[derive(Element)]
#[el(
    div,
    class = "relative box-border h-full max-w-[100vw] flex flex-col bg-bui-surface-solid text-bui-fg \
    [box-shadow:0_24px_64px_rgba(0,0,0,0.55)] overflow-y-auto"
)]
pub struct Sheet<C: Html> {
    #[attr(class)]
    #[default]
    pub side: SheetSide,
    #[attr(class)]
    #[default]
    pub size: SheetSize,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub content: C,
}

#[derive(Element)]
#[el(
    div,
    class = "flex flex-wrap items-center justify-between gap-2 py-4 bui-inset shrink-0 bui-border-b"
)]
pub struct SheetHeader<L: Html, R: Html = ()> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub title: L,
    #[el]
    pub actions: R,
}

#[derive(Element)]
#[el(div, class = "flex-auto overflow-y-auto py-4 bui-inset")]
pub struct SheetBody<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub body: C,
}

#[derive(Element)]
#[el(
    div,
    class = "flex flex-wrap items-center justify-end gap-2 py-3 bui-inset shrink-0 bui-border-t bg-bui-surface-muted"
)]
pub struct SheetFooter<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub body: C,
}
