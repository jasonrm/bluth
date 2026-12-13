use bluth::datastar::{Event, On, attr, bind, class_when, show, text};
use bluth::{Element, Html, Not, SignalKey, Signals, Toggle};
use bluth_ui::{AriaBool, CheckboxCard, Skeleton, SkeletonShape, Toolbar, Tooltip};

#[derive(Default, Signals)]
struct Note {
    bold: bool,
    italic: bool,
    underline: bool,
    strike: bool,
    mono: bool,
    center: bool,
    highlight: bool,
    charts: bool,
    comments: bool,
    approved: bool,
}

impl Note {
    // Keep draft text out of requests made by other gallery examples.
    const TEXT: SignalKey<String> = SignalKey::new("_note");
}

#[derive(Element)]
#[el(div, class = "flex flex-col gap-4")]
struct Editor<C: Html> {
    #[attr(signals)]
    #[default(Note { charts: true, ..Note::default() })]
    signals: Note,
    #[el]
    content: C,
}

#[derive(Element)]
#[el(button, type = "button", class = "gallery-tool bui-focus",
    attr("aria-pressed", AriaBool(*key)), On::new(Event::Click, Toggle(*key)))]
struct Tool {
    #[data]
    key: SignalKey<bool>,
    #[attr(aria-label)]
    label: &'static str,
    #[attr(class)]
    #[default("")]
    class: &'static str,
    #[el]
    icon: &'static str,
}

#[derive(Element)]
#[el(div, class = "flex items-center gap-1")]
struct Group<C: Html>(C);

#[derive(Element)]
#[el(textarea, aria-label = "Report note", rows = 2,
    class = "bui-focus rounded-bui-md border border-solid border-bui-control bg-bui-surface p-3 resize-y",
    bind(Note::TEXT), class_when("font-bold", Note::BOLD),
    class_when("italic", Note::ITALIC), class_when("note-underline", Note::UNDERLINE),
    class_when("note-strike", Note::STRIKE), class_when("font-bui-mono", Note::MONO),
    class_when("text-center", Note::CENTER), class_when("note-highlight", Note::HIGHLIGHT))]
struct Message(&'static str);

#[derive(Element)]
#[el(div, class = "grid grid-cols-2 gap-3 text-bui-sm")]
struct Extras<C: Html>(C);

#[derive(Element)]
struct Extra {
    #[el(strong, class = "block font-medium")]
    title: &'static str,
    #[el(span, class = "text-bui-xs text-bui-muted")]
    detail: &'static str,
}

#[derive(Element)]
#[el(
    button,
    type = "button",
    class = "gallery-approve bui-control bui-pill bui-focus",
    attr("aria-pressed", AriaBool(Note::APPROVED)),
    On::new(Event::Click, Toggle(Note::APPROVED))
)]
struct Approval {
    #[el(svg, viewBox = "0 0 20 20", aria-hidden = "true", fill = "none", stroke = "currentColor", stroke-width = "2")]
    icon: Check,
    #[el(span)]
    label: &'static str,
}

#[derive(Element)]
struct Check {
    #[el(circle, cx = "10", cy = "10", r = "9")]
    ring: (),
    #[el(path, d = "M5 10l3 3 7-7", stroke-linecap = "round", stroke-linejoin = "round")]
    tick: (),
}

#[derive(Element)]
#[el(div, class = "flex items-center gap-3", aria-hidden = "true", show(Not(Note::APPROVED)))]
struct Placeholder {
    #[el]
    avatar: Skeleton,
    #[el(div, class = "flex flex-col flex-1 gap-2")]
    lines: (Skeleton, Skeleton),
}

#[derive(Element)]
#[el(
    div,
    role = "status",
    class = "flex flex-wrap items-center gap-2 text-bui-sm",
    show(Note::APPROVED)
)]
struct Receipt {
    #[el(strong, class = "w-full [overflow-wrap:anywhere]", text(Note::TEXT))]
    note: (),
    #[el(span, class = "text-bui-success-fg")]
    state: &'static str,
    #[el(span, class = "text-bui-muted", show(Note::CHARTS))]
    charts: &'static str,
    #[el(span, class = "text-bui-muted", show(Note::COMMENTS))]
    comments: &'static str,
}

pub(super) fn preview() -> impl Html {
    let tool = |key, label, icon, class| {
        Tooltip::new(
            Tool {
                key,
                label,
                icon,
                class,
            },
            label,
        )
    };
    let toolbar = Toolbar::new(
        "Text styles",
        (
            Group((
                tool(Note::BOLD, "Bold", "B", "font-bold"),
                tool(Note::ITALIC, "Italic", "I", "italic font-serif"),
                tool(Note::UNDERLINE, "Underline", "U", "underline"),
                tool(Note::STRIKE, "Strikethrough", "S", "line-through"),
            )),
            Group((
                tool(Note::MONO, "Monospace", "{}", "font-bui-mono"),
                tool(Note::CENTER, "Center text", "≡", "text-xl"),
            )),
            Group(tool(Note::HIGHLIGHT, "Highlight", "A", "note-underline")),
        ),
    );
    let cards = Extras((
        CheckboxCard::new(
            Note::CHARTS,
            Extra {
                title: "Charts",
                detail: "Include trends",
            },
        ),
        CheckboxCard::new(
            Note::COMMENTS,
            Extra {
                title: "Comments",
                detail: "Include replies",
            },
        ),
    ));
    Editor::new((
        toolbar,
        Message("The weekly report is ready."),
        cards,
        Approval {
            icon: Check::new(),
            label: "Approve",
        },
        Receipt::new("Approved", "With charts", "With comments"),
        Placeholder {
            avatar: Skeleton {
                shape: SkeletonShape::Circle,
                ..Skeleton::default()
            },
            lines: (
                Skeleton::default(),
                Skeleton {
                    class: "max-w-[60%]",
                    ..Skeleton::default()
                },
            ),
        },
    ))
}
