use bluth::datastar::preserve_attr;
use bluth::{Attrs, ClassTokens, Element, Html};

#[derive(Element)]
#[el(details, class = "bui-collapsible", preserve_attr("open"))]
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
    #[el(summary, class = "bui-collapsible-trigger")]
    pub trigger: S,
    #[el(div, class = "bui-collapsible-body")]
    pub body: C,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum SkeletonShape {
    #[default]
    #[class("bui-skeleton-line")]
    Line,
    #[class("bui-skeleton-block")]
    Block,
    #[class("bui-skeleton-circle")]
    Circle,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class("bui-skeleton")]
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
