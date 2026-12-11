use std::borrow::Cow;

use crate::attr::classes;
use crate::datastar::{Event, KeyedTarget, On, PatchElements, Target, bind, signals};
use crate::el::{button, div, form, input, li, span, ul};
use crate::{Document, Either, Element, Route, Signals, attr, each};

#[derive(Debug, Clone, Copy, Route)]
#[route(POST "/todos")]
struct CreateTodoUrl;

#[derive(Debug, Clone, Copy, Route)]
#[route(DELETE "/todos/{todo_id}")]
struct DeleteTodoUrl {
    todo_id: u32,
}

const TODO_LIST: Target = Target::new("todo-list");
const TODO_ITEM: KeyedTarget<u32> = KeyedTarget::new("todo-");

#[derive(Default, Signals)]
struct TodoSignals {
    new_todo: String,
}

#[derive(Element)]
#[el(li, TODO_ITEM.at(*id), class = "todo-item")]
struct TodoItem {
    #[data]
    id: u32,
    #[el(span)]
    text: String,
    #[el(button, type = "button", On::new(Event::Click, DeleteTodoUrl::new(*id)))]
    #[default("×")]
    delete: &'static str,
}

#[derive(Element)]
#[el(ul, TODO_LIST, class = "todos")]
struct TodoList {
    #[el]
    items: Vec<TodoItem>,
}

#[derive(Element)]
#[el(
    input,
    type = "text",
    placeholder = "New todo...",
    bind(TodoSignals::NEW_TODO)
)]
struct TodoInput;

#[derive(Element)]
#[el(button, class = "rounded px-3 py-2 text-white")]
struct Button<A = (), C = &'static str> {
    #[attr(type)]
    #[default("button")]
    kind: &'static str,
    #[attr(class)]
    #[default(None)]
    class: Option<&'static str>,
    #[attr(disabled)]
    #[default(false)]
    disabled: bool,
    #[attr]
    #[default(())]
    attrs: A,
    #[el]
    label: C,
}

#[derive(Element)]
#[el(form, On { prevent: true, ..On::new(Event::Submit, CreateTodoUrl) })]
struct TodoForm {
    #[attr(signals)]
    #[default(TodoSignals::default())]
    signals: TodoSignals,
    #[el]
    #[default(TodoInput)]
    input: TodoInput,
    #[el]
    #[default(Button { kind: "submit", class: Some("bg-blue-600"), ..Button::new("Add") })]
    submit: Button,
}

#[test]
fn todo_components_defaults_and_integration() {
    let list = TodoList {
        items: vec![TodoItem::new(1, "Learn <Rust>".to_owned())],
    };
    let manual = ul(
        (TODO_LIST, attr::class("todos")),
        li(
            (TODO_ITEM.at(1), attr::class("todo-item")),
            (
                span((), "Learn <Rust>"),
                button(
                    (
                        attr::kind("button"),
                        On::new(Event::Click, DeleteTodoUrl::new(1)),
                    ),
                    "×",
                ),
            ),
        ),
    );
    assert_eq!(list.to_string(), manual.to_string());

    let tf = TodoForm::new();
    let manual_tf = form(
        (
            On {
                prevent: true,
                ..On::new(Event::Submit, CreateTodoUrl)
            },
            signals(TodoSignals::default()),
        ),
        (
            input((
                attr::kind("text"),
                attr::placeholder("New todo..."),
                bind(TodoSignals::NEW_TODO),
            )),
            button(
                (
                    attr::class("rounded px-3 py-2 text-white bg-blue-600"),
                    attr::kind("submit"),
                ),
                "Add",
            ),
        ),
    );
    assert_eq!(tf.to_string(), manual_tf.to_string());

    let custom_btn = Button {
        kind: "button",
        class: None,
        disabled: true,
        attrs: attr::id("b"),
        label: span((), "Go"),
    };
    assert_eq!(
        custom_btn.to_string(),
        r#"<button class="rounded px-3 py-2 text-white" type="button" disabled id="b"><span>Go</span></button>"#
    );
    assert!(
        div((), each([1u32, 2], |id| TodoItem::new(*id, id.to_string())))
            .to_string()
            .contains("<span>2</span>")
    );
    assert!(
        Document::new(&list)
            .to_string()
            .starts_with("<!doctype html><ul")
    );
    assert!(
        PatchElements::new(&list)
            .to_string()
            .contains(r#"data: elements <ul id="todo-list""#)
    );
}

#[test]
fn stacked_wrappers_doctype_svg_enums_generics_and_classes() {
    #[derive(Element)]
    #[el(html, doctype, lang = "en")]
    struct MiniDoc {
        #[el(head)]
        #[el(meta, charset = "utf-8")]
        head: (),
        #[el(body, class = "page")]
        #[el(main)]
        #[el(p, class = "lead")]
        body: &'static str,
    }

    #[derive(Element)]
    #[el(svg, viewBox = "0 0 24 24", width = 24, height = 24, fill = "none")]
    struct CheckIcon {
        #[el(path, d = "M5 13l4 4L19 7", stroke = "currentColor", stroke-width = 2)]
        path: (),
    }

    #[derive(Element)]
    struct Frag {
        #[el(span)]
        a: &'static str,
        #[el]
        b: Option<Hit>,
        #[el(input, type = "hidden")]
        c: (),
    }

    #[derive(Element)]
    #[el(li)]
    struct Hit(&'static str);

    #[derive(Element)]
    #[el(span, id = "s")]
    struct Slot;

    #[derive(Element)]
    #[el(a, id = format_args!("user-{id}"), data-config = "{ok: true}", aria-label = label)]
    struct Link<'a> {
        #[data]
        id: &'a str,
        #[data]
        label: &'a str,
        #[attr(href)]
        href: DeleteTodoUrl,
        #[attr(title)]
        title: Option<&'a str>,
        #[el]
        text: &'a str,
    }

    #[derive(Element)]
    enum Results {
        Empty(&'static str),
        #[el(ul, class = "list-disc")]
        Matches(Vec<Hit>),
    }

    #[derive(Element)]
    #[el(div, class = "alert")]
    enum Alert {
        #[attr(class = "info")]
        Info(&'static str),
        #[el(p, class = "sub")]
        Sub(&'static str),
    }

    #[derive(Element)]
    #[el(input)]
    enum Field {
        #[attr(type = "text")]
        Text {
            #[attr(name)]
            name: &'static str,
        },
        #[attr(type = "checkbox")]
        Check {
            #[attr(checked)]
            checked: bool,
        },
    }

    #[derive(Element)]
    #[el(custom = "my-card")]
    struct Card<B, const N: usize> {
        #[el]
        items: [B; N],
    }

    #[derive(Element)]
    #[el(div, class = "item", class = done.then_some("done"))]
    struct Row {
        #[data]
        done: bool,
        #[attr(class)]
        extra: Option<&'static str>,
        #[el]
        label: &'static str,
    }

    #[derive(Element)]
    #[el(span)]
    struct EmptyCls {
        #[attr(class)]
        c: Option<&'static str>,
    }

    assert_eq!(
        MiniDoc::new("Hello").to_string(),
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"></head><body class="page"><main><p class="lead">Hello</p></main></body></html>"#
    );
    assert_eq!(
        CheckIcon::new().to_string(),
        r#"<svg viewBox="0 0 24 24" width="24" height="24" fill="none"><path d="M5 13l4 4L19 7" stroke="currentColor" stroke-width="2"></path></svg>"#
    );
    assert_eq!(
        Frag::new("x", Some(Hit("y"))).to_string(),
        r#"<span>x</span><li>y</li><input type="hidden">"#
    );
    assert_eq!(
        Frag::new("x", None).to_string(),
        r#"<span>x</span><input type="hidden">"#
    );
    assert_eq!(Slot.to_string(), r#"<span id="s"></span>"#);

    let link = Link {
        id: r#"1" & <x>"#,
        label: "Go",
        href: DeleteTodoUrl::new(4),
        title: Some("t"),
        text: "hi",
    };
    assert_eq!(
        link.to_string(),
        r#"<a id="user-1&quot; &amp; &lt;x&gt;" data-config="{ok: true}" aria-label="Go" href="/todos/4" title="t">hi</a>"#
    );
    assert_eq!(
        Link {
            title: None,
            ..link
        }
        .to_string(),
        r#"<a id="user-1&quot; &amp; &lt;x&gt;" data-config="{ok: true}" aria-label="Go" href="/todos/4">hi</a>"#
    );

    assert_eq!(Results::Empty("none").to_string(), "none");
    assert_eq!(
        Results::Matches(vec![Hit("a")]).to_string(),
        r#"<ul class="list-disc"><li>a</li></ul>"#
    );
    assert_eq!(
        Alert::Info("ok").to_string(),
        r#"<div class="alert info">ok</div>"#
    );
    assert_eq!(
        Alert::Sub("ok").to_string(),
        r#"<div class="alert"><p class="sub">ok</p></div>"#
    );
    assert_eq!(
        Field::Text { name: "q" }.to_string(),
        r#"<input type="text" name="q">"#
    );
    assert_eq!(
        Field::Check { checked: true }.to_string(),
        r#"<input type="checkbox" checked>"#
    );
    assert_eq!(
        Card { items: ["a", "b"] }.to_string(),
        "<my-card>ab</my-card>"
    );
    assert_eq!(
        Row {
            done: true,
            extra: Some("mt-4"),
            label: "x"
        }
        .to_string(),
        r#"<div class="item done mt-4">x</div>"#
    );
    assert_eq!(
        Row {
            done: false,
            extra: None,
            label: "x"
        }
        .to_string(),
        r#"<div class="item">x</div>"#
    );
    assert_eq!(EmptyCls { c: None }.to_string(), "<span></span>");
    assert_eq!(EmptyCls { c: Some("") }.to_string(), "<span></span>");
    assert_eq!(
        div(
            classes((
                Cow::Borrowed("a"),
                vec!["b", ""],
                Either::<&str, &str>::Left("c\"&"),
                Box::new("d")
            )),
            ()
        )
        .to_string(),
        r#"<div class="a b c&quot;&amp; d"></div>"#
    );
}

#[test]
fn more_than_sixteen_fields_and_attrs() {
    macro_rules! wide_struct {
        ($($f:ident),+) => {
            #[derive(Default, Element)]
            #[el(div, $(attr::data(stringify!($f), "1")),+)]
            struct Wide { $(#[el] $f: u8,)+ }
        };
    }
    wide_struct!(a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p, q);
    let rendered = Wide::default().to_string();
    assert!(rendered.contains(r#"data-a="1""#));
    assert!(rendered.contains(r#"data-q="1""#));
    assert!(rendered.ends_with(">00000000000000000</div>"));
}

#[test]
fn element_supports_standard_html5_editing_and_drag_globals() {
    #[derive(Element)]
    #[el(input, type = "text", autocomplete = "off", autocorrect = "off", autocapitalize = "none", spellcheck = "false", enterkeyhint = "search")]
    struct SearchInput;

    #[derive(Element)]
    #[el(button, type = "button", draggable = "true", translate = "no")]
    struct DragPill(&'static str);

    assert_eq!(
        SearchInput.to_string(),
        r#"<input type="text" autocomplete="off" autocorrect="off" autocapitalize="none" spellcheck="false" enterkeyhint="search">"#
    );
    assert_eq!(
        DragPill("neon").to_string(),
        r#"<button type="button" draggable="true" translate="no">neon</button>"#
    );
}
