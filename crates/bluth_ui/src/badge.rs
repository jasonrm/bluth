use bluth::{ClassTokens, Element, Html};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum BadgeVariant {
    #[default]
    #[class("bg-bui-primary text-bui-primary-fg border-transparent")]
    Default,
    #[class("bg-bui-secondary text-bui-secondary-fg border-bui-strong")]
    Secondary,
    #[class("[background:transparent] text-bui-muted border-bui-strong")]
    Outline,
    #[class("bg-bui-success-bg border-bui-success text-bui-success-fg")]
    Success,
    #[class("bg-bui-warning-bg border-bui-warning text-bui-warning-fg")]
    Warning,
    #[class("bg-bui-danger-bg border-bui-danger text-bui-danger-fg")]
    Destructive,
    #[class("bg-bui-info-bg border-bui-info text-bui-info-fg")]
    Info,
}

#[derive(Element)]
#[el(
    span,
    class = "inline-flex items-center gap-1 rounded-bui-sm border border-solid py-0.5 px-2 \
    text-bui-xs font-medium leading-4 whitespace-nowrap"
)]
pub struct Badge<C: Html = &'static str> {
    #[attr(class)]
    #[default]
    pub variant: BadgeVariant,
    #[class(true = "font-bui-mono")]
    #[default]
    pub mono: bool,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub label: C,
}
