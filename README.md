# bluth

Typed HTML and Datastar primitives for Rust. Components are plain Rust structs and enums (`#[derive(Element)]`) built on typed `Html`/`Attrs` values — auto-escaped, zero template files, zero HTML/interpolation DSLs, no fluent builders.

## Installation

```sh
cargo add bluth --features axum
```

## Example

A todo app with typed signals, routes, targets, and SSE patches:

```rust
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::Router;
use bluth::attr::Attr;
use bluth::datastar::{
    Action, On, PatchElements, PatchMode, PatchSignals, SseEvents, Target, bind, signals_of,
};
use bluth::{Document, Element, Signal, SignalMap, Signals, define_url};

define_url!(TodosUrl, "/todos");
define_url!(TodoUrl, "/todos", todo_id: u32);

const TODO_LIST: Target = Target("todo-list");

#[derive(Default, Signals)]
pub struct TodoSignals {
    pub new_todo: String,
}

#[derive(Element)]
#[element(li)]
#[attr(class = "todo-item")]
pub struct TodoItem {
    #[data]
    pub id: u32,
    #[element(span)]
    pub text: String,
    #[element(button)]
    #[attr(On::new("click", Action::Delete(TodoUrl::new(*id))))]
    pub delete: &'static str,
}

#[derive(Element)]
#[element(input)]
#[attr(type = "text", placeholder = "New todo...", bind(TodoSignals::NEW_TODO))]
pub struct TodoInput;

#[derive(Element)]
#[element(form)]
#[attr(On { prevent: true, ..On::new("submit", Action::Post(TodosUrl)) })]
pub struct TodoForm {
    #[attr]
    pub signals: Attr<SignalMap>,
    #[element]
    pub input: TodoInput,
    #[element(button)]
    #[attr(type = "submit")]
    pub submit: &'static str,
}

#[derive(Element)]
#[element(ul)]
#[attr(TODO_LIST.id(), class = "todos")]
pub struct TodoList {
    #[element]
    pub items: Vec<TodoItem>,
}

#[derive(Element)]
#[element(html)]
#[attr(lang = "en")]
pub struct TodoPage {
    #[element(head)]
    pub head: TodoHead,
    #[element(body)]
    #[attr(class = "container")]
    pub body: TodoBody,
}

#[derive(Element)]
pub struct TodoHead {
    #[element(meta)]
    #[attr(charset = "utf-8")]
    pub charset: (),
    #[element(title)]
    pub title: &'static str,
    #[element(link)]
    #[attr(rel = "stylesheet", href = "/app.css")]
    pub stylesheet: (),
    #[element(script)]
    #[attr(
        src = "https://cdn.jsdelivr.net/gh/starfederation/datastar@v1.0.2/bundles/datastar.js",
        type = "module"
    )]
    pub datastar: (),
}

#[derive(Element)]
#[element(div)]
#[attr(class = "container")]
pub struct TodoBody {
    #[element(h1)]
    pub heading: &'static str,
    #[element]
    pub form: TodoForm,
    #[element]
    pub list: TodoList,
}

async fn index() -> impl IntoResponse {
    let initial = TodoSignals::default();

    Document::new(TodoPage {
        head: TodoHead {
            charset: (),
            title: "My Todos",
            stylesheet: (),
            datastar: (),
        },
        body: TodoBody {
            heading: "My Todos",
            form: TodoForm {
                signals: signals_of(&initial).expect("signals"),
                input: TodoInput,
                submit: "Add",
            },
            list: TodoList {
                items: vec![
                    TodoItem { id: 1, text: "Learn Rust".to_owned(), delete: "×" },
                    TodoItem { id: 2, text: "Build with Bluth".to_owned(), delete: "×" },
                ],
            },
        },
    })
}

async fn add_todo(Signal(TodoSignals { new_todo }): Signal<TodoSignals>) -> impl IntoResponse {
    let clear = PatchSignals::from_entries(vec![
        TodoSignals::NEW_TODO.entry(String::new()).expect("clear"),
    ]);
    let append = PatchElements {
        selector: Some(TODO_LIST.selector()),
        mode: PatchMode::Append,
        ..PatchElements::new(TodoItem { id: 3, text: new_todo, delete: "×" })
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

- `#[derive(Element)]` for struct and enum components with compile-time HTML5 tag/void/attribute contracts, explicit field roles (`#[element]`, `#[attr]`, `#[data]`), and zero-allocation `ClassTokens` class merging
- Plain Rust HTML building blocks (`el::*`, `attr::*`, `Document`) with automatic text & attribute escaping
- Zero-allocation composition via tuples, `Option`, `Either`, `Each`, `MapOr`, `Text`, and `Raw`
- `#[derive(Signals)]` for scoped, camelCase Datastar signal structs and `SignalKey<T>` constants
- Typed Datastar primitives: `Target`, `Action`, `On`, `OnInterval`, `ds::bind`, `ds::indicator`, `ds::signals_of`
- Axum integration: `Document: IntoResponse`, `Signal<T>`, `SignalMap`, `PatchElements`, `PatchSignals`, `SseEvents`, `SseStream`
- `define_url!` for static and percent-encoded parameterized routes

## License

MIT
