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

#[derive(Element)]
#[el(
    div,
    role = "status",
    class = "flex flex-col gap-1 rounded-bui-md border border-solid py-3 px-4 text-bui-sm"
)]
pub struct Alert<C: Html = String> {
    #[attr(class)]
    #[default]
    pub variant: AlertVariant,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(div, class = "text-bui-xs font-semibold uppercase tracking-[0.05em]")]
    #[default(None)]
    pub title: Option<&'static str>,
    #[el(div, class = "[line-height:1.5]")]
    pub message: C,
}

#[derive(Element)]
#[el(div, no_new, target, class = "empty:hidden")]
pub struct NoticeSlot<C: Html = String> {
    #[data]
    pub target: Target<Self>,
    #[attr(class)]
    pub class: &'static str,
    #[el]
    pub alert: Option<Alert<C>>,
}

impl<C: Html> NoticeSlot<C> {
    pub const fn new(id: &'static str) -> Self {
        Self {
            target: Target::new(id),
            class: "",
            alert: None,
        }
    }

    pub fn patch(self, alert: Option<Alert<C>>) -> PatchElements<Self> {
        PatchElements::new(Self { alert, ..self })
    }
}
