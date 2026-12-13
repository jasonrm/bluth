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
