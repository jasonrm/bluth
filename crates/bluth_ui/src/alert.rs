use bluth::datastar::{PatchElements, Target};
use bluth::{ClassTokens, Element, Html};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum AlertVariant {
    #[default]
    #[class("bui-alert-default")]
    Default,
    #[class("bui-alert-info")]
    Info,
    #[class("bui-alert-success")]
    Success,
    #[class("bui-alert-warning")]
    Warning,
    #[class("bui-alert-destructive")]
    Destructive,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class("bui-alert")]
pub struct AlertStyle {
    pub variant: AlertVariant,
}

#[derive(Element)]
#[el(div, role = "status")]
pub struct Alert<C: Html = String> {
    #[attr(class)]
    #[default]
    pub style: AlertStyle,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(div, class = "bui-alert-title")]
    #[default(None)]
    pub title: Option<&'static str>,
    #[el(div, class = "bui-alert-message")]
    pub message: C,
}

#[derive(Element)]
#[el(div, target, class = "bui-notice-slot")]
pub struct NoticeSlot<C: Html = String> {
    #[data]
    pub target: Target,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    #[default(None)]
    pub alert: Option<Alert<C>>,
}

impl NoticeSlot<String> {
    pub fn patch(
        target: Target,
        variant: AlertVariant,
        title: &'static str,
        message: impl Into<String>,
    ) -> PatchElements<Self> {
        PatchElements::new(Self {
            target,
            class: "",
            alert: Some(Alert {
                style: AlertStyle { variant },
                class: "",
                title: Some(title),
                message: message.into(),
            }),
        })
    }

    pub const fn clear(target: Target) -> PatchElements<Self> {
        PatchElements::new(Self {
            target,
            class: "",
            alert: None,
        })
    }
}
