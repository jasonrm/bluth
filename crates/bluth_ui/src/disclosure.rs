use bluth::datastar::preserve_attr;
use bluth::{Attrs, ClassTokens, Element, Html};

#[derive(Element)]
#[el(
    details,
    class = "rounded-bui-md border border-solid border-bui bg-bui-surface",
    preserve_attr("open")
)]
pub struct Collapsible<S: Html, C: Html, A: Attrs = ()> {
    #[attr(open)]
    #[default(false)]
    pub open: bool,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[attr]
    #[default(())]
    pub attrs: A,
    #[el(
        summary,
        class = "bui-chevron flex items-center justify-between gap-2 py-2.5 px-3.5 \
        text-bui-compact font-medium text-bui-fg cursor-pointer list-none select-none"
    )]
    pub trigger: S,
    #[el(div, class = "pt-0 px-3.5 pb-3.5 flex flex-col gap-3")]
    pub body: C,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum SkeletonShape {
    #[default]
    #[class("h-3.5 w-full rounded-bui-sm")]
    Line,
    #[class("h-16 w-full rounded-bui-md")]
    Block,
    #[class("h-8 w-8 rounded-full")]
    Circle,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class("bg-bui-secondary bui-pulse")]
pub struct SkeletonStyle {
    pub shape: SkeletonShape,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Element)]
#[el(div, aria-hidden = "true")]
pub struct Skeleton {
    #[attr(class)]
    #[default]
    pub style: SkeletonStyle,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
}

impl Default for Skeleton {
    fn default() -> Self {
        Self::new()
    }
}
