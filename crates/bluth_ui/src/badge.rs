use bluth::{ClassTokens, Element, Html};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum BadgeVariant {
    #[default]
    #[class("bui-badge-default")]
    Default,
    #[class("bui-badge-secondary")]
    Secondary,
    #[class("bui-badge-outline")]
    Outline,
    #[class("bui-badge-success")]
    Success,
    #[class("bui-badge-warning")]
    Warning,
    #[class("bui-badge-destructive")]
    Destructive,
    #[class("bui-badge-info")]
    Info,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class("bui-badge")]
pub struct BadgeStyle {
    pub variant: BadgeVariant,
    #[class(true = "bui-badge-mono")]
    pub mono: bool,
}

#[derive(Element)]
#[el(span)]
pub struct Badge<C: Html = &'static str> {
    #[attr(class)]
    #[default]
    pub style: BadgeStyle,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub label: C,
}
