use bluth::Element;

#[derive(Element)]
#[el(div, class = "flex flex-col gap-2")]
pub(super) struct Swatch {
    #[el(div, class = "h-14 rounded-bui-md border border-solid border-bui", class = color)]
    sample: (),
    #[data]
    color: &'static str,
    #[el(code, class = "text-bui-xs text-bui-muted")]
    token: &'static str,
}

#[derive(Element)]
#[el(div, class = "grid grid-cols-2 sm:grid-cols-4 gap-4")]
pub(super) struct Palette(Vec<Swatch>);

pub(super) fn preview() -> Palette {
    Palette(vec![
        Swatch::new("bg-bui-bg", "--bui-bg"),
        Swatch::new("bg-bui-surface", "--bui-surface"),
        Swatch::new("bg-bui-secondary", "--bui-secondary"),
        Swatch::new("bg-bui-primary", "--bui-primary"),
    ])
}
