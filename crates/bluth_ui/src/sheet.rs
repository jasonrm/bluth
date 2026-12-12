use bluth::datastar::{Event, IntoAction, On, PatchElements, Target};
use bluth::{Attrs, ClassTokens, Element, Html};

use crate::modal::BackdropDismiss;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum SheetSide {
    #[class("bui-sheet-left")]
    Left,
    #[default]
    #[class("bui-sheet-right")]
    Right,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum SheetSize {
    #[class("bui-sheet-sm")]
    Sm,
    #[default]
    #[class("bui-sheet-md")]
    Md,
    #[class("bui-sheet-lg")]
    Lg,
    #[class("bui-sheet-full")]
    Full,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class("bui-sheet")]
pub struct SheetStyle {
    pub side: SheetSide,
    pub size: SheetSize,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class(
    "bui-sheet-backdrop",
    when(side: SheetSide::Left) => "bui-sheet-backdrop-left",
    when(side: SheetSide::Right) => "bui-sheet-backdrop-right",
)]
pub struct SheetBackdropStyle {
    #[data]
    pub side: SheetSide,
}

#[derive(Element)]
#[el(div, target, class = "bui-sheet-host")]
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
#[el(div, class = "bui-sheet-header")]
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
#[el(div, class = "bui-sheet-body")]
pub struct SheetBody<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub body: C,
}

#[derive(Element)]
#[el(div, class = "bui-sheet-footer")]
pub struct SheetFooter<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub body: C,
}
