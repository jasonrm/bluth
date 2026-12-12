use bluth::datastar::{PatchElements, Target};
use bluth::{ClassTokens, Element, Html};

use crate::alert::AlertVariant;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class(
    "pointer-events-auto flex items-center justify-between gap-3 rounded-bui-md border \
        border-solid py-2.5 px-3.5 text-bui-compact [box-shadow:0_12px_32px_rgba(0,0,0,0.45)]",
    when(variant: AlertVariant::Default) => "bg-bui-surface-solid border-bui text-bui-fg \
        [--bui-message:var(--bui-fg-muted)]",
    when(variant: AlertVariant::Info) => "bg-bui-info-bg border-bui-info text-bui-info-fg",
    when(variant: AlertVariant::Success) => "bg-bui-success-bg border-bui-success text-bui-success-fg",
    when(variant: AlertVariant::Warning) => "bg-bui-warning-bg border-bui-warning text-bui-warning-fg",
    when(variant: AlertVariant::Destructive) => "bg-bui-danger-bg border-bui-danger text-bui-danger-fg",
)]
pub struct ToastStyle {
    #[data]
    pub variant: AlertVariant,
}

#[derive(Element)]
#[el(div, role = "status", aria-live = "polite")]
pub struct Toast<C: Html = String, A: Html = ()> {
    #[attr(class)]
    #[default]
    pub style: ToastStyle,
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

#[derive(Element)]
#[el(
    div,
    target,
    class = "fixed bottom-5 left-1/2 [transform:translateX(-50%)] [z-index:70] \
    [max-width:min(32rem,calc(100vw_-_2rem))] pointer-events-none empty:hidden"
)]
pub struct ToastSlot<C: Html = String, A: Html = ()> {
    #[data]
    pub target: Target,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    #[default(None)]
    pub toast: Option<Toast<C, A>>,
}

impl ToastSlot<String, ()> {
    pub fn patch(
        target: Target,
        variant: AlertVariant,
        title: Option<&'static str>,
        message: impl Into<String>,
    ) -> PatchElements<Self> {
        PatchElements::new(Self {
            target,
            class: "",
            toast: Some(Toast {
                style: ToastStyle { variant },
                class: "",
                content: ToastContent {
                    title,
                    message: message.into(),
                },
                action: (),
            }),
        })
    }

    pub const fn clear(target: Target) -> PatchElements<Self> {
        PatchElements::new(Self {
            target,
            class: "",
            toast: None,
        })
    }
}
