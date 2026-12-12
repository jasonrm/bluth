use bluth::datastar::{Event, IntoAction, On, PatchElements, Target};
use bluth::{Attrs, ClassTokens, Element, Html};

use crate::modal::BackdropDismiss;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum SheetSide {
    #[class("[border-right:1px_solid_var(--bui-border)]")]
    Left,
    #[default]
    #[class("[border-left:1px_solid_var(--bui-border)]")]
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

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class(
    "relative h-full max-w-[100vw] flex flex-col bg-bui-surface-solid text-bui-fg \
    [box-shadow:0_24px_64px_rgba(0,0,0,0.55)] overflow-hidden"
)]
pub struct SheetStyle {
    pub side: SheetSide,
    pub size: SheetSize,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class(
    "fixed inset-0 [z-index:55] [background:rgba(0,0,0,0.55)] [backdrop-filter:blur(2px)] flex",
    when(side: SheetSide::Left) => "justify-start",
    when(side: SheetSide::Right) => "justify-end",
)]
pub struct SheetBackdropStyle {
    #[data]
    pub side: SheetSide,
}

#[derive(Element)]
#[el(div, target, class = "empty:hidden")]
pub struct SheetHost<D: Html = ()> {
    #[data]
    pub target: Target,
    #[el]
    #[default(None)]
    pub sheet: Option<D>,
}

impl SheetHost<()> {
    pub const fn close(target: Target) -> PatchElements<Self> {
        PatchElements::new(Self {
            target,
            sheet: None,
        })
    }
}

#[derive(Element)]
#[el(div)]
pub struct SheetDialog<C: Html, A: Attrs = ()> {
    #[attr(class)]
    #[default]
    pub backdrop_style: SheetBackdropStyle,
    #[attr(class)]
    #[default("")]
    pub backdrop_class: &'static str,
    #[attr]
    #[default(())]
    pub backdrop_attrs: A,
    #[data]
    #[default(SheetStyle::default())]
    pub style: SheetStyle,
    #[data]
    #[default("")]
    pub class: &'static str,
    #[el(div, class = style, class = class, role = "dialog", aria-modal = "true")]
    pub content: C,
}

impl<C: Html, R: IntoAction> SheetDialog<C, On<BackdropDismiss<R>>> {
    pub const fn dismissible(side: SheetSide, on_close: R, content: C) -> Self {
        Self {
            backdrop_style: SheetBackdropStyle { side },
            backdrop_class: "",
            backdrop_attrs: On::new(Event::Click, BackdropDismiss(on_close)),
            style: SheetStyle {
                side,
                size: SheetSize::Md,
            },
            class: "",
            content,
        }
    }
}

#[derive(Element)]
#[el(
    div,
    class = "flex items-center justify-between gap-3 py-3.5 px-5 bui-border-b"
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
#[el(div, class = "flex-auto overflow-y-auto py-4 px-5")]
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
    class = "flex items-center justify-end gap-2 py-3 px-5 bui-border-t bg-bui-surface-muted"
)]
pub struct SheetFooter<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub body: C,
}
