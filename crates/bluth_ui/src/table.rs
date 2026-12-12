use bluth::datastar::Target;
use bluth::{Element, Html};

#[derive(Element)]
#[el(
    div,
    no_new,
    target,
    class = "w-full overflow-x-auto rounded-bui-md border border-solid border-bui"
)]
pub struct DataTable<H: Html, B: Html> {
    /// Target the scroll container so a patch never sends detached table rows.
    #[data]
    pub target: Option<Target<Self>>,
    #[data]
    pub label: Option<&'static str>,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(table, aria-label = label, class = "w-full text-bui-sm text-left border-collapse")]
    pub table: TableInner<H, B>,
}

impl<H: Html, B: Html> DataTable<H, B> {
    pub const fn new(head: H, body: B) -> Self {
        Self {
            class: "",
            target: None,
            label: None,
            table: TableInner { head, body },
        }
    }
}

#[derive(Element)]
#[el(tr)]
pub struct Row<C: Html>(pub C);

#[derive(Element)]
pub struct TableInner<H: Html, B: Html> {
    #[el(
        thead,
        class = "bg-bui-surface text-bui-xxs uppercase tracking-[0.05em] text-bui-muted bui-border-b"
    )]
    #[el(tr)]
    pub head: H,
    #[el(tbody, class = "bui-tbody bg-bui-surface-muted")]
    pub body: B,
}

#[derive(Element)]
#[el(
    th,
    scope = "col",
    class = "py-2.5 px-2 sm:px-4 font-medium whitespace-nowrap"
)]
pub struct Th<C: Html = &'static str>(pub C);

#[derive(Element)]
#[el(td, class = "py-3 px-2 sm:px-4 align-middle")]
pub struct Td<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub body: C,
}
