use bluth::datastar::{PatchElements, Target};
use bluth::{Element, Html};

use crate::alert::AlertVariant;

#[derive(Element)]
#[el(div, class = "pointer-events-auto flex items-center justify-between gap-3 rounded-bui-md border \
        border-solid py-2.5 px-3.5 text-bui-compact [box-shadow:0_12px_32px_rgba(0,0,0,0.45)]", when(variant: AlertVariant::Default) => "[--bui-message:var(--bui-fg-muted)]")]
pub struct Toast<C: Html = String, A: Html = ()> {
    #[attr(class)]
    #[default]
    pub variant: AlertVariant,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(div, class = "flex flex-col gap-0.5 min-w-0")]
    pub content: ToastContent<C>,
    #[el]
    #[default(())]
    pub action: A,
}

#[derive(Element)]
pub struct ToastContent<C: Html = String> {
    #[el(div, class = "font-semibold text-bui-xs")]
    #[default(None)]
    pub title: Option<&'static str>,
    #[el(div, class = "[color:var(--bui-message,inherit)] [line-height:1.4]")]
    pub message: C,
}

/// Mount the empty slot before sending patches. The live region persists when
/// a message is replaced or dismissed, so updates do not require moving focus.
#[derive(Element)]
#[el(
    div,
    no_new,
    target,
    role = "status",
    aria-live = "polite",
    aria-atomic = "true",
    class = "fixed bottom-5 left-1/2 [transform:translateX(-50%)] [z-index:70] \
    [max-width:min(32rem,calc(100vw_-_2rem))] pointer-events-none"
)]
pub struct ToastSlot<C: Html = String, A: Html = ()> {
    #[data]
    pub target: Target<Self>,
    #[attr(class)]
    pub class: &'static str,
    #[el]
    pub toast: Option<Toast<C, A>>,
}

impl<C: Html, A: Html> ToastSlot<C, A> {
    pub const fn new(id: &'static str) -> Self {
        Self {
            target: Target::new(id),
            class: "w-max",
            toast: None,
        }
    }

    pub fn patch(self, toast: Option<Toast<C, A>>) -> PatchElements<Self> {
        PatchElements::new(Self { toast, ..self })
    }
}
