use bluth::datastar::{PatchElements, Target};
use bluth::{ClassTokens, Element, Html};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum AlertVariant {
    #[default]
    #[class("bg-bui-surface border-bui text-bui-fg")]
    Default,
    #[class("bg-bui-info-bg border-bui-info text-bui-info-fg")]
    Info,
    #[class("bg-bui-success-bg border-bui-success text-bui-success-fg")]
    Success,
    #[class("bg-bui-warning-bg border-bui-warning text-bui-warning-fg")]
    Warning,
    #[class("bg-bui-danger-bg border-bui-danger text-bui-danger-fg")]
    Destructive,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class("flex flex-col gap-1 rounded-bui-md border border-solid py-3 px-4 text-bui-sm")]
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
    #[el(
        div,
        class = "text-bui-xs font-semibold uppercase tracking-[0.05em] [opacity:0.85]"
    )]
    #[default(None)]
    pub title: Option<&'static str>,
    #[el(div, class = "[line-height:1.5]")]
    pub message: C,
}

#[derive(Element)]
#[el(div, target, class = "empty:hidden")]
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
