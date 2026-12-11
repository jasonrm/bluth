use bluth::{Attrs, ClassTokens, Element, Html};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class("bui-card")]
pub struct CardStyle {
    #[class(true = "bui-card-clip")]
    pub clip: bool,
}

#[derive(Element)]
#[el(section)]
pub struct Card<B: Html, A: Attrs = ()> {
    #[attr(class)]
    #[default]
    pub style: CardStyle,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[attr]
    #[default(())]
    pub attrs: A,
    #[el]
    pub body: B,
}

#[derive(Element)]
#[el(div, class = "bui-card-header")]
pub struct CardHeader<L: Html, R: Html = ()> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(div, class = "bui-card-header-text")]
    pub title: L,
    #[el(div, class = "bui-card-header-actions")]
    pub actions: R,
}

#[derive(Element)]
#[el(h2, class = "bui-card-title")]
pub struct CardTitle<C: Html = &'static str>(pub C);

#[derive(Element)]
#[el(p, class = "bui-card-description")]
pub struct CardDescription<C: Html = &'static str>(pub C);

#[derive(Element)]
#[el(div, class = "bui-card-content")]
pub struct CardContent<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub body: C,
}

#[derive(Element)]
#[el(div, class = "bui-card-footer")]
pub struct CardFooter<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub body: C,
}
