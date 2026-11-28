# bluth

Typed HTML and Datastar primitives for Rust. Markup is plain Rust values (`tag(attrs, children)`) implementing `Html` — auto-escaped, zero template files, zero HTML proc-macros, no fluent builders.

## Installation

```sh
cargo add bluth --features axum
```

## Example

A todo app with typed signals, routes, targets, and SSE patches:

```rust
use axum::response::IntoResponse;
use axum::routing::{delete, get, post};
use axum::Router;
use bluth::attr::{charset, class, href, id, kind, lang, placeholder, rel, src};
use bluth::datastar::{
    Action, On, PatchElements, PatchMode, PatchSignals, SseEvents, Target, bind, signals_of,
};
use bluth::el::{body, button, div, form, h1, head, html, input, li, link, meta, script, span, title, ul};
use bluth::{Document, Html, Signal, Signals, define_url};

define_url!(TodosUrl, "/todos");
define_url!(TodoUrl, "/todos", todo_id: u32);

const TODO_LIST: Target = Target("todo-list");

#[derive(Default, Signals)]
pub struct TodoSignals {
    pub new_todo: String,
}

fn todo_item(todo_id: u32, text: &str) -> impl Html {
    li(
        class("todo-item"),
        (
            span((), text.to_owned()),
            button(
                On::new("click", Action::Delete(TodoUrl::new(todo_id))),
                "×",
            ),
        ),
    )
}

async fn index() -> impl IntoResponse {
    let initial = TodoSignals::default();

    Document::new(html(
        lang("en"),
        (
            head(
                (),
                (
                    meta(charset("utf-8")),
                    title((), "My Todos"),
                    link((rel("stylesheet"), href("/app.css"))),
                    script(
                        (
                            src("https://cdn.jsdelivr.net/gh/starfederation/datastar@v1.0.2/bundles/datastar.js"),
                            kind("module"),
                        ),
                        (),
                    ),
                ),
            ),
            body(
                class("container"),
                div(
                    class("container"),
                    (
                        h1((), "My Todos"),
                        form(
                            (
                                signals_of(&initial).expect("signals"),
                                On {
                                    prevent: true,
                                    ..On::new("submit", Action::Post(TodosUrl))
                                },
                            ),
                            (
                                input((
                                    kind("text"),
                                    placeholder("New todo..."),
                                    bind(TodoSignals::NEW_TODO),
                                )),
                                button(kind("submit"), "Add"),
                            ),
                        ),
                        ul(
                            (TODO_LIST.id(), class("todos")),
                            (
                                todo_item(1, "Learn Rust"),
                                todo_item(2, "Build with Bluth"),
                            ),
                        ),
                    ),
                ),
            ),
        ),
    ))
}

async fn add_todo(Signal(TodoSignals { new_todo }): Signal<TodoSignals>) -> impl IntoResponse {
    let clear = PatchSignals::from_entries(vec![
        TodoSignals::NEW_TODO.entry(String::new()).expect("clear"),
    ]);
    let append = PatchElements {
        selector: Some(TODO_LIST.selector()),
        mode: PatchMode::Append,
        ..PatchElements::new(todo_item(3, &new_todo))
    };

    SseEvents((clear, append))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(index))
        .route(TodosUrl::PATTERN, post(add_todo));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
```

## Features

- Plain Rust HTML values (`el::*`, `attr::*`, `Document`) with automatic text & attribute escaping
- Zero-allocation composition via tuples, `Option`, `Either`, `Each`, `MapOr`, `Text`, and `Raw`
- `#[derive(Signals)]` for scoped, camelCase Datastar signal structs and `SignalKey<T>` constants
- Typed Datastar primitives: `Target`, `Action`, `On`, `OnInterval`, `ds::bind`, `ds::indicator`, `ds::signals_of`
- Axum integration: `Document: IntoResponse`, `Signal<T>`, `SignalMap`, `PatchElements`, `PatchSignals`, `SseEvents`, `SseStream`
- `define_url!` for static and percent-encoded parameterized routes

## License

MIT
