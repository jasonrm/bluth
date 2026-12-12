use bluth::{Attrs, ClassTokens, Element, Html};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class("rounded-bui-lg border border-solid border-bui bg-bui-surface text-bui-fg")]
pub struct CardStyle {
    #[class(true = "overflow-hidden")]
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
#[el(
    div,
    class = "flex flex-wrap items-center justify-between gap-2 py-4 px-5 bui-border-b"
)]
pub struct CardHeader<L: Html, R: Html = ()> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(div, class = "flex flex-col gap-0.5 min-w-0")]
    pub title: L,
    #[el(div, class = "flex flex-wrap items-center gap-2")]
    pub actions: R,
}

#[derive(Element)]
#[el(h2, class = "m-0 text-bui-sm font-semibold tracking-[-0.01em]")]
pub struct CardTitle<C: Html = &'static str>(pub C);

#[derive(Element)]
#[el(p, class = "m-0 text-bui-xs text-bui-muted")]
pub struct CardDescription<C: Html = &'static str>(pub C);

#[derive(Element)]
#[el(div, class = "p-5 flex flex-col gap-4")]
pub struct CardContent<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub body: C,
}

#[derive(Element)]
#[el(
    div,
    class = "flex flex-wrap items-center justify-between gap-2 py-3.5 px-5 bui-border-t \
    bg-bui-surface-muted [border-bottom-left-radius:var(--bui-radius-lg)] \
    [border-bottom-right-radius:var(--bui-radius-lg)]"
)]
pub struct CardFooter<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub body: C,
}
