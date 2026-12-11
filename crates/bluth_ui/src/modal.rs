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
#[el(div, target, class = "bui-modal-host")]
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
#[el(div, class = "bui-modal-backdrop")]
pub struct ModalDialog<C: Html, A: Attrs = ()> {
    #[attr]
    #[default(())]
    pub backdrop_attrs: A,
    #[attr(class)]
    #[default("")]
    pub backdrop_class: &'static str,
    #[el(div, class = "bui-modal-dialog", role = "dialog", aria-modal = "true")]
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
#[el(div, class = "bui-modal-header")]
pub struct ModalHeader<L: Html, R: Html = ()> {
    #[el]
    pub title: L,
    #[el]
    pub actions: R,
}

#[derive(Element)]
#[el(div, class = "bui-modal-body")]
pub struct ModalBody<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub body: C,
}

#[derive(Element)]
#[el(div, class = "bui-modal-footer")]
pub struct ModalFooter<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub body: C,
}
