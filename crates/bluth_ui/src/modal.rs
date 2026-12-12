use std::fmt;

use bluth::datastar::{Event, IntoAction, On, PatchElements, Target};
use bluth::{Attrs, Element, Html};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackdropDismiss<A>(pub A);

impl<A: IntoAction> IntoAction for BackdropDismiss<A> {
    fn write_action(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("if (evt.target === el) ")?;
        self.0.write_action(f)
    }
}

#[derive(Element)]
#[el(div, target, class = "empty:hidden")]
pub struct ModalHost<D: Html = ()> {
    #[data]
    pub target: Target,
    #[el]
    #[default(None)]
    pub dialog: Option<D>,
}

impl ModalHost<()> {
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
    class = "fixed inset-0 [z-index:60] [background:rgba(0,0,0,0.75)] \
    [backdrop-filter:blur(4px)] flex items-center justify-center p-4"
)]
pub struct ModalDialog<C: Html, A: Attrs = ()> {
    #[attr]
    #[default(())]
    pub backdrop_attrs: A,
    #[attr(class)]
    #[default("")]
    pub backdrop_class: &'static str,
    #[el(div, class = "w-full max-w-[48rem] max-h-[86vh] flex flex-col rounded-bui-lg border \
        border-solid border-bui bg-bui-surface-solid text-bui-fg \
        [box-shadow:0_24px_64px_rgba(0,0,0,0.7)] overflow-hidden", role = "dialog", aria-modal = "true")]
    pub content: C,
}

impl<C: Html, R: IntoAction> ModalDialog<C, On<BackdropDismiss<R>>> {
    pub const fn dismissible(on_close: R, content: C) -> Self {
        Self {
            backdrop_attrs: On::new(Event::Click, BackdropDismiss(on_close)),
            backdrop_class: "",
            content,
        }
    }
}

#[derive(Element)]
#[el(
    div,
    class = "flex flex-wrap items-center justify-between gap-3 py-3.5 px-5 bui-border-b"
)]
pub struct ModalHeader<L: Html, R: Html = ()> {
    #[el]
    pub title: L,
    #[el]
    pub actions: R,
}

#[derive(Element)]
#[el(div, class = "py-4 px-5 overflow-y-auto flex-auto")]
pub struct ModalBody<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub body: C,
}

#[derive(Element)]
#[el(
    div,
    class = "flex items-center justify-between gap-3 py-3 px-5 bui-border-t bg-bui-surface-muted"
)]
pub struct ModalFooter<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub body: C,
}
