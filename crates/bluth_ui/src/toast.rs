use bluth::datastar::{PatchElements, Target};
use bluth::{ClassTokens, Element, Html};

use crate::alert::AlertVariant;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class(
    "bui-toast",
    when(variant: AlertVariant::Default) => "bui-toast-default",
    when(variant: AlertVariant::Info) => "bui-toast-info",
    when(variant: AlertVariant::Success) => "bui-toast-success",
    when(variant: AlertVariant::Warning) => "bui-toast-warning",
    when(variant: AlertVariant::Destructive) => "bui-toast-destructive",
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
    #[el(div, class = "bui-toast-content")]
    pub content: ToastContent<C>,
    #[el]
    #[default(())]
    pub action: A,
}

#[derive(Element)]
pub struct ToastContent<C: Html = String> {
    #[el(div, class = "bui-toast-title")]
    #[default(None)]
    pub title: Option<&'static str>,
    #[el(div, class = "bui-toast-message")]
    pub message: C,
}

#[derive(Element)]
#[el(div, target, class = "bui-toast-slot")]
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
