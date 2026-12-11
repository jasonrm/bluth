use bluth::{Element, Html};

#[derive(Element)]
#[el(div, class = "bui-table-wrap")]
pub struct DataTable<H: Html, B: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(table, class = "bui-table")]
    pub table: TableInner<H, B>,
}

#[derive(Element)]
pub struct TableInner<H: Html, B: Html> {
    #[el(thead, class = "bui-thead")]
    #[el(tr)]
    pub head: H,
    #[el(tbody, class = "bui-tbody")]
    pub body: B,
}

#[derive(Element)]
#[el(th, class = "bui-th")]
pub struct Th<C: Html = &'static str>(pub C);

#[derive(Element)]
#[el(td, class = "bui-td")]
pub struct Td<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub body: C,
}
