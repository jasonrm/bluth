use std::borrow::Cow;

use crate::attr::{Attr, classes};
use crate::datastar::{Action, On, PatchElements, Target, bind, signals_of};
use crate::el::{button, div, form, input, li, span, ul};
use crate::{Document, Either, Element, SignalMap, Signals, attr, each};

#[allow(dead_code)]
mod routes {
    define_url!(TodosUrl, "/todos");
    define_url!(TodoUrl, "/todos", todo_id: u32);
}
use routes::{TodoUrl, TodosUrl};

const TODO_LIST: Target = Target("todo-list");

#[derive(Default, Signals)]
struct TodoSignals {
    new_todo: String,
}

#[derive(Element)]
#[element(li)]
#[attr(class = "todo-item")]
struct TodoItem {
    #[data]
    id: u32,
    #[element(span)]
    text: String,
    #[element(button)]
    #[attr(On::new("click", Action::Delete(TodoUrl::new(*id))))]
    delete: &'static str,
}

#[derive(Element)]
#[element(ul)]
#[attr(TODO_LIST.id(), class = "todos")]
struct TodoList {
    #[element]
    items: Vec<TodoItem>,
}

#[derive(Element)]
#[element(input)]
#[attr(
    type = "text",
    placeholder = "New todo...",
    bind(TodoSignals::NEW_TODO)
)]
struct TodoInput;

#[derive(Element)]
#[element(button)]
#[attr(class = "rounded px-3 py-2 text-white")]
struct Button<A = (), C = &'static str> {
    #[attr(type)]
    kind: &'static str,
    #[attr(class)]
    class: Option<&'static str>,
    #[attr(disabled)]
    disabled: bool,
    #[attr]
    attrs: A,
    #[element]
    label: C,
}

#[derive(Element)]
#[element(form)]
#[attr(On { prevent: true, ..On::new("submit", Action::Post(TodosUrl)) })]
struct TodoForm {
    #[attr]
    signals: Attr<SignalMap>,
    #[element]
    input: TodoInput,
    #[element]
    submit: Button,
}

#[test]
fn todo_components_and_integration() {
    let list = TodoList {
        items: vec![TodoItem {
            id: 1,
            text: "Learn <Rust>".to_owned(),
            delete: "×",
        }],
    };
    let manual = ul(
        (TODO_LIST.id(), attr::class("todos")),
        li(
            attr::class("todo-item"),
            (
                span((), "Learn <Rust>"),
                button(On::new("click", Action::Delete(TodoUrl::new(1))), "×"),
            ),
        ),
    );
    assert_eq!(list.to_string(), manual.to_string());

    let sig = signals_of(&TodoSignals::default()).expect("signals");
    let tf = TodoForm {
        signals: sig,
        input: TodoInput,
        submit: Button {
            kind: "submit",
            class: Some("bg-blue-600"),
            disabled: false,
            attrs: (),
            label: "Add",
        },
    };
    let manual_tf = form(
        (
            On {
                prevent: true,
                ..On::new("submit", Action::Post(TodosUrl))
            },
            signals_of(&TodoSignals::default()).expect("signals"),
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
        div(
            (),
            each([1u32, 2], |id| TodoItem {
                id: *id,
                text: id.to_string(),
                delete: "×"
            })
        )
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
            .contains("data: elements <ul id=\"todo-list\"")
    );
}

#[test]
fn shapes_attrs_data_enums_generics_and_classes() {
    #[derive(Element)]
    struct Frag {
        #[element(span)]
        a: &'static str,
        #[element]
        b: Option<Hit>,
        #[element(input)]
        #[attr(type = "hidden")]
        c: (),
    }
    #[derive(Element)]
    #[element(li)]
    struct Hit(#[element] &'static str);
    #[derive(Element)]
    #[element(span)]
    #[attr(id = "s")]
    struct Slot;
    #[derive(Element)]
    #[element(a)]
    #[attr(id = format_args!("user-{id}"), data-config = "{ok: true}", aria-label = label, http-equiv = "refresh")]
    struct Link<'a> {
        #[data]
        id: &'a str,
        #[data]
        label: &'a str,
        #[attr(href)]
        href: TodoUrl,
        #[attr(title?)]
        title: Option<&'a str>,
        #[attr(disabled)]
        disabled: bool,
        #[element]
        text: &'a str,
    }
    #[derive(Element)]
    enum Results {
        Empty(#[element] &'static str),
        #[element(ul)]
        #[attr(class = "list-disc")]
        Matches(#[element] Vec<Hit>),
    }
    #[derive(Element)]
    #[element(div)]
    #[attr(class = "alert")]
    enum Alert {
        #[attr(class = "info")]
        Info(#[element] &'static str),
        #[element(p)]
        #[attr(class = "sub")]
        Sub(#[element] &'static str),
    }
    #[derive(Element)]
    #[element(input)]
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
    #[element(custom = "my-card")]
    struct Card<B, const N: usize> {
        #[element]
        items: [B; N],
    }
    #[derive(Element)]
    #[element(div)]
    #[attr(class = "item", class = done.then_some("done"))]
    struct Row {
        #[data]
        done: bool,
        #[attr(class)]
        extra: Option<&'static str>,
        #[element]
        label: &'static str,
    }
    #[derive(Element)]
    #[element(span)]
    struct EmptyCls {
        #[attr(class)]
        c: Option<&'static str>,
    }

    assert_eq!(
        Frag {
            a: "x",
            b: Some(Hit("y")),
            c: ()
        }
        .to_string(),
        r#"<span>x</span><li>y</li><input type="hidden">"#
    );
    assert_eq!(
        Frag {
            a: "x",
            b: None,
            c: ()
        }
        .to_string(),
        r#"<span>x</span><input type="hidden">"#
    );
    assert_eq!(Slot.to_string(), r#"<span id="s"></span>"#);
    let link = Link {
        id: r#"1" & <x>"#,
        label: "Go",
        href: TodoUrl::new(4),
        title: Some("t"),
        disabled: true,
        text: "hi",
    };
    assert_eq!(
        link.to_string(),
        r#"<a id="user-1&quot; &amp; &lt;x&gt;" data-config="{ok: true}" aria-label="Go" http-equiv="refresh" href="/todos/4" title="t" disabled>hi</a>"#
    );
    assert_eq!(
        Link {
            title: None,
            disabled: false,
            ..link
        }
        .to_string(),
        r#"<a id="user-1&quot; &amp; &lt;x&gt;" data-config="{ok: true}" aria-label="Go" http-equiv="refresh" href="/todos/4">hi</a>"#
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
            #[element(div)]
            #[attr($(attr::data(stringify!($f), "1")),+)]
            struct Wide { $(#[element] $f: u8,)+ }
        };
    }
    wide_struct!(a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p, q);
    let rendered = Wide::default().to_string();
    assert!(rendered.contains(r#"data-a="1""#));
    assert!(rendered.contains(r#"data-q="1""#));
    assert!(rendered.ends_with(">00000000000000000</div>"));
}
