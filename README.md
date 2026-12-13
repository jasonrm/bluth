# bluth

Typed HTML and Datastar primitives for Rust (`1.100.1+`). Components are plain Rust structs and enums (`#[derive(Element)]`) built on typed `Html`/`Attrs` values — auto-escaped, zero template files, zero HTML/interpolation DSLs, no fluent builders.

## Installation

```sh
cargo add bluth --features axum
```

## Example

A todo app with typed routes, signals, targets, defaults, and SSE patches:

```rust
use axum::Router;
use axum::response::IntoResponse;
use bluth::datastar::{
    Event, KeyedTarget, On, PatchElements, PatchMode, PatchSignals, RemoveElements, SseEvents,
    Target, bind,
};
use bluth::{Element, Endpoint, Route, RouteParams, Signal, Signals};

#[derive(Clone, Copy, Route)]
#[route(GET "/")]
pub struct HomeUrl;

#[derive(Clone, Copy, Route)]
#[route(POST "/todos")]
pub struct CreateTodoUrl;

#[derive(Clone, Copy, Route)]
#[route(DELETE "/todos/{todo_id}")]
pub struct DeleteTodoUrl {
    pub todo_id: u32,
}

const TODO_LIST: Target = Target::new("todo-list");
const TODO_ITEM: KeyedTarget<u32> = KeyedTarget::new("todo-");

#[derive(Default, Signals)]
pub struct TodoSignals {
    pub new_todo: String,
}

#[derive(Element)]
#[el(li, TODO_ITEM.at(*id), class = "todo-item")]
pub struct TodoItem {
    #[data]
    pub id: u32,
    #[el(span)]
    pub text: String,
    #[el(button, type = "button", On::new(Event::Click, DeleteTodoUrl::new(*id)))]
    #[default("×")]
    pub delete: &'static str,
}

#[derive(Element)]
#[el(input, type = "text", placeholder = "New todo...", bind(TodoSignals::NEW_TODO))]
pub struct TodoInput;

#[derive(Element)]
#[el(form, On { prevent: true, ..On::new(Event::Submit, CreateTodoUrl) })]
pub struct TodoForm {
    #[attr(signals)]
    #[default(TodoSignals::default())]
    pub signals: TodoSignals,
    #[el]
    #[default(TodoInput)]
    pub input: TodoInput,
    #[el(button, type = "submit")]
    #[default("Add")]
    pub submit: &'static str,
}

#[derive(Element)]
#[el(ul, TODO_LIST, class = "todos")]
pub struct TodoList {
    #[el]
    pub items: Vec<TodoItem>,
}

#[derive(Element)]
#[el(html, doctype, lang = "en")]
pub struct TodoPage {
    #[el(head)]
    pub head: TodoHead,
    #[el(body, class = "container")]
    #[el(main)]
    pub body: TodoBody,
}

#[derive(Element)]
pub struct TodoHead {
    #[el(meta, charset = "utf-8")]
    pub charset: (),
    #[el(title)]
    pub title: &'static str,
    #[el(link, rel = "stylesheet", href = "/app.css")]
    pub stylesheet: (),
    #[el(
        script,
        src = "https://cdn.jsdelivr.net/gh/starfederation/datastar@v1.0.5/bundles/datastar.js",
        type = "module"
    )]
    pub datastar: (),
}

#[derive(Element)]
pub struct TodoBody {
    #[el(h1)]
    #[default("My Todos")]
    pub heading: &'static str,
    #[el]
    #[default(TodoForm::new())]
    pub form: TodoForm,
    #[el]
    pub list: TodoList,
}

async fn index() -> impl IntoResponse {
    TodoPage {
        head: TodoHead::new("My Todos"),
        body: TodoBody::new(TodoList {
            items: vec![
                TodoItem::new(1, "Learn Rust".to_owned()),
                TodoItem::new(2, "Build with Bluth".to_owned()),
            ],
        }),
    }
}

async fn add_todo(Signal(TodoSignals { new_todo }): Signal<TodoSignals>) -> impl IntoResponse {
    let clear = PatchSignals::new((TodoSignals::NEW_TODO, ""));
    let append = PatchElements {
        selector: Some(TODO_LIST.selector()),
        mode: PatchMode::Append,
        ..PatchElements::new(TodoItem::new(3, new_todo))
    };
    SseEvents((clear, append))
}

async fn delete_todo(RouteParams(DeleteTodoUrl { todo_id }): RouteParams<DeleteTodoUrl>) -> impl IntoResponse {
    RemoveElements::new(TODO_ITEM.at(todo_id))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .merge(Endpoint::<HomeUrl>::router(index))
        .merge(Endpoint::<CreateTodoUrl>::router(add_todo))
        .merge(Endpoint::<DeleteTodoUrl>::router(delete_todo));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
```

## Features

- **`#[derive(Element)]`**: unified `#[el(tag, ...attrs)]`, stackable field wrappers, `#[el(html, doctype)]`, `#[default(...)]` + synthesized code-free `new(...)`, bare tuple fields, per-tag HTML5/SVG attribute & literal contracts, `AttrValue` (direct `Option<T>` attributes), zero-allocation `ClassTokens` class merging, compound `when(...) => "..."` class rules, and boolean `#[class(true = "...", false = "...")]` fields
- **`#[derive(ClassTokens)]`**: CVA-style typed variant enums and composable style structs with base classes, boolean flags, compound `when(...)` pattern rules, per-component `#[default(...)]` (`new()` + `Default` synthesis), and the `ClassNames` decorator (`cargo run -p bluth --example cva`)
- **`#[derive(Route)]`**: method-safe (`#[route(POST "/users/{id}")]`) and method-agnostic (`#[route("/users/{id}")]`) routes with mid-path params, `#[query]` fields, `Endpoint<R>`, and Axum `RouteParams<T>` extraction
- **`#[derive(Signals)]`**: zero-allocation streaming JSON signals (`#[attr(signals)]`), tuple-based `PatchSignals::new((Key, value))`, dynamic `DynamicSignal::new(name, value)`, `SignalMap::{str, optional}`, and refactor-safe `SignalExpr` values (`!flag`, `Equal`, `NotEmpty`, `Assign`, `Toggle`, `RawExpr`)
- **Typed Datastar v1.0.5 & Axum integration**: all 21 core Datastar attributes (`InitialSignals`, `Bind`, `JsonSignals`, `On`, `OnInterval`, `OnIntersect`, `OnSignalPatch`, `OnSignalPatchFilter`, `Init`, `Ignore`, `ErrorText`, `Deferred`, `Show`, `TextExpr`, `ClassWhen`, `ClassesWhen`, `AttrExpr`, `StyleExpr`, `Effect`, `ds::ref_`, `ds::computed`, `ds::indicator`, `ds::ignore_morph`, `ds::preserve_attr`), core actions (`Peek`, `SetAll`, `ToggleAll`, `Action::Get/Post/Put/Patch/Query/Delete`, `ActionOptions`, `ActionRequest::persistent`, `RequestCancellation`), `Target<C>`, `KeyedTarget<K, C>`, `PatchElements` (incl. `view_transition_selector`), `RemoveElements`, `PatchSignals`, `Redirect`, `View<L>` / `Layout` / `RequestKind`, `SseEvents`, `SseStream`, `AsyncSse`, `WatchSse`, `BroadcastSse`
- **Modern Rust (`1.100.1+`)**: `!` (never type) impls, `std::fmt::from_fn` / `format_args!`, `core::range`, `format_into`, `AllocatedHtml` (`std::alloc::Allocator`), `DropGuard` SSE disconnect cleanup, and `#[diagnostic::do_not_recommend]` + `#[diagnostic::on_unimplemented]` compiler errors
- **`bluth::testing`**: `SseTranscript`, `SseBody`, `Pretty`, `DatastarGet`, `DatastarGetSignals`, `DatastarPost`
- **Optional companion crates**:
  - **`bluth_assets`**: bundled offline Datastar v1.0.5 JS, `encre-css` + CSS minification `build.rs` helper (`AssetBuild`), content-hashed `StaticAsset` / `AssetCatalog` Axum router (`ETag` + `304 Not Modified`), and typed `StylesheetLink` / `ScriptModule` head elements
  - **`bluth_ui`**: optional composable controls, typed feedback and native dialogs, styled with component-local utilities and overridable `--bui-*` custom properties.

## Composing bluth_ui components

Run `BLUTH_DOCS_ADDR=127.0.0.1:9123 cargo run -p bluth_docs` and open
[`/ui`](http://127.0.0.1:9123/ui) for a working [settings example](crates/bluth_docs/src/ui.rs).
It uses the bundled Datastar runtime, typed routes and real SSE responses.

Give a reusable behavior a type, and use values for variations of that behavior.
For example, email is an input kind; validation is a relationship between a
control, an error signal and a server action:

```rust
let email = ValidatedField {
    kind: InputKind::Email,
    ..ValidatedField::new("Email", Preferences::EMAIL, Preferences::EMAIL_ERROR, ValidateUrl)
};

let review = Button {
    pending: Some(Pending(Preferences::REVIEWING)),
    ..Button::action(ReviewUrl, "Review settings")
};

Card::new(CardContent::new((email, review)))
```

Initialize the signals on the enclosing component with `#[attr(signals)]`.
Use distinct keys for independent controls. Validation returns a string signal
patch (empty means valid). The server still checks the submitted values.

- Pass content to `Popover::new(open, label, panel)`, not another trigger button.
  The popover supplies the native button and coordinates its state with the panel.
- Use `Dialog<Modal<C>, R>`, `Dialog<Sheet<C>, R>` or `Dialog<CommandPanel<C>, R>`
  for a named destination. Render the closed dialog once. Return `.patch(Some(panel))`
  to open it and `.patch(None)` to close it. Use the same `DialogHeader`,
  `DialogBody` and `DialogFooter` in a modal or a sheet. Include a visible close action.
- Mount feedback with `const TOAST: ToastSlot = ToastSlot::new("toast");` or
  `const NOTICE: NoticeSlot = NoticeSlot::new("notice");`. Patch the same slot to
  show or clear its content. Use `EmptyState::new(title, description)` for a
  placeholder, or `EmptyState::from((title, description, actions))` for one with actions.
- Compose tables with `DataTable::new((Th("ID"), Th("Status")), rows)`.
  Each row is an ordinary component, for example `Row((Td::new("42"), Td::new("Ready")))`.

### Autocomplete

The [gallery example](crates/bluth_docs/src/ui/gallery/autocomplete.rs) pairs
a local list with a server-backed airport search. Give each field a unique key.
Use plain text suggestions when the display text is also the value to insert.

```rust
let options = ["Economy", "Business"].map(Suggestion);
let cabin = Autocomplete::new("Cabin class", SignalKey::new("_cabin"), options);
let airport = Autocomplete::remote("Departure airport", Flight::AIRPORT, AirportsUrl);
```

The remote field sends just the query, even for an underscore-prefixed key.
For context-dependent matches use `Lookup::Request` with an explicitly filtered
`ActionRequest` instead of the default `Lookup::Query`. Return
`PatchElements::new(Suggestions { key, query, items })` with the original query
and your filtered suggestions. The input stays mounted. Clearing the input,
pressing Escape or leaving the field dismisses pending results. The field
accepts free text; validate it on the server if a selection is required.

### Server search, confirmations and commands

The [subscriptions example](crates/bluth_docs/src/ui/subscriptions.rs) runs at
[`/ui/subscriptions`](http://127.0.0.1:9123/ui/subscriptions). Its changes last
until reload. Search sends a debounced action; the server patches the table's
typed target, leaving the search input and its focus in place.

```rust
let search = SearchField::new("Search topics", Subscriptions::SEARCH, SearchUrl);
let prompt = Confirmation::new("Pause weekly emails?", CancelUrl, "Pause");
let form = Form {
    pending: Some(Subscriptions::SAVING),
    ..Form::new(ChangeUrl { id: 2, paused: true }, prompt)
};
```

`Form` runs a typed action on submit, keeping native constraint validation.
A pending signal prevents repeated submission. `Confirmation` focuses Cancel
when opened inside a dialog. Use the same dismissal route for Cancel and Escape.

For a small local list, `CommandPanel::new(query, items)` filters
`CommandItem` labels without a request. Wrap related items in `CommandGroup`.
Arrow keys move focus between the input and enabled matches. Enter in the input
activates the first match. In the list, Home and End jump to the first and last
matches. Tab retains its native behavior.

### Server-rendered collections

Try [Live jobs](http://127.0.0.1:9123/ui/jobs) and its [Rust source](crates/bluth_docs/src/ui/jobs.rs).
This is a page-local simulation: review state resets on reload and progress
streams for 15 seconds. It uses ordinary `DataTable` components, not a grid
that owns the data source.

```rust
let row = Selection::new(Jobs::SELECTED, [job.id], job.name);
let page = Selection::new(Jobs::SELECTED, visible_ids, "Select this page");
let actions = BulkActions::new(Jobs::SELECTED, Button::action(ArchiveUrl, "Archive"));
```

- Initialize one `SignalKey<Vec<K>>` per selection. Use distinct, stable scalar IDs,
  not row positions. A header checkbox affects only its supplied IDs; partial
  membership renders a mixed state. The server must validate submitted IDs.
- `SortHeader` announces the current direction and accepts an action for the next
  ordering. `Pager::new(previous, summary, next)` accepts optional in-place actions;
  keep `CursorPager` for ordinary links.
- Use `Deferred` to load a typed region when visible. Patch the table and pager
  together. Keep independent progress updates in `PatchSignals` so they never
  replace the focused control or reset the selection.

## Interactive component gallery

Run `BLUTH_DOCS_ADDR=127.0.0.1:9123 cargo run -p bluth_docs` and open the [Bluth UI gallery](http://127.0.0.1:9123/ui/gallery).
Compare dark and light themes, change control sizing, and try the examples without
leaving the page. Scrolling the examples highlights the current section and
shows the corresponding [Rust module](crates/bluth_docs/src/ui/gallery).
Each file scrolls independently and keeps its place when you return. On a phone, use **Rust** in the sticky section rail to open a split view.

In the [Playground](http://127.0.0.1:9123/ui/gallery#playground), hover a
formatting button for half a second, then move across the toolbar. Hints appear
immediately until the pointer leaves. Use Tab to enter the toolbar, arrow keys
to move, and Space to toggle. The checkbox cards and approval button update the
report locally.
Expand the comparisons under Actions, Forms and Feedback to exercise button sizes,
input validation and alert variants. In [Overlays](http://127.0.0.1:9123/ui/gallery#overlays),
choose a sheet width and placement, then open **Alert commands**. Arrow keys skip
disabled commands. Escape returns to the sheet, then to the original trigger.
In Feedback, simulate a second export before dismissing the first. Mount an empty
`ToastSlot` before patching it: the slot owns the polite live region, while
`Toast` supplies the message and optional action.

The Applications section links to settings,
subscription management and live jobs.

The Playwright suite in `e2e/variants.spec.ts` attaches screenshots of these
expanded sections at 320px and 1280px in both themes. Run it with the HTML
reporter to review the images. Contrast, accessible names and keyboard behavior
are checked directly rather than inferred from screenshots.

### Interaction details

- `Toolbar::new(label, groups)` uses native buttons and one tab stop. Direct
  children are groups; CSS gap rules draw dividers, with vertical separators
  between groups on browsers without gap rules. Wrap a named control in
  `Tooltip::new(control, "Hint")` for a short pointer or keyboard hint.
- `Skeleton` shapes share a viewport-sized shimmer. Override `--bui-skeleton`
  and `--bui-skeleton-highlight` for custom colors. Reduced motion keeps the
  placeholders still.

## Extending a component

Start with the behavior you need. A checkbox that looks like a card is still a
`CheckboxField`. Its `class` goes on the clickable label, and its two direct
children are a native input and a span containing your phrasing content. The
default layout uses low-specificity CSS so an application class can replace it.

```rust
let charts = CheckboxField {
    class: "punched",
    ..CheckboxField::new(Note::CHARTS, "Include charts")
};
```

For the playground’s hole-punched edge, use **Download punched.rs** in the
playground’s Rust pane or copy
[`punched.rs`](crates/bluth_docs/src/ui/gallery/playground/punched.rs) next to
your `build.rs`. Declare `mod punched;` and use
`append_css: vec![bluth_ui::STYLESHEET.into(), punched::RULES.into()]`
in the asset build below. The recipe includes the WebKit fallback, keyboard
focus and forced-color handling. Adjust `--punch-size` and `--punch-gap` locally.
Neither this treatment nor the approval button's pill geometry is in the
library stylesheet.

For extra **typed attributes**, pass the usual `new` arguments and then the
attributes as one tuple to `from`. Set ordinary options by struct update:

```rust
let charts = CheckboxField {
    class: "punched",
    ..CheckboxField::from((Note::CHARTS, "Include charts", attr::name("charts")))
};
let bold = Button::from(("Bold", Pressed(Note::BOLD)));
```

Use a tuple of attributes for multiple additions. `Pressed` pairs `aria-pressed`
with the click action. It works equally well on your own
`#[el(button, type = "button", Pressed(*key))]` without adopting button styling.
The [playground](crates/bluth_docs/src/ui/gallery/playground.rs) shows both
approaches. Native controls keep keyboard handling and signal binding.

## Styling bluth_ui

Load `bluth_ui::STYLESHEET` once. It contains the theme and component styles, generated
and minified when the library builds. It does not include a reset (preflight).
Applications don't need to scan dependency sources or run a separate CSS compiler.

To bundle it with your application's hashed stylesheet, include `bluth_ui` and
`bluth_assets` (with the `build` feature) as build dependencies. In `build.rs`:

```rust
fn main() {
    bluth_assets::AssetBuild {
        append_css: vec![bluth_ui::STYLESHEET.into()],
        ..bluth_assets::AssetBuild::default()
    }
    .emit_from_env()
    .expect("generate application assets");
}
```

The default theme is dark. Set `data-theme="light"` on the root element for light
mode. Override `--bui-*` properties after the library styles or on a parent of the
components you want to retheme. Pair `--bui-primary` with `--bui-primary-fg` and
`--bui-danger` with `--bui-danger-contrast` for filled actions. Use
`--bui-control-border` for input boundaries, `--bui-ring` for keyboard focus,
and `--bui-selected` for selected table rows. The stylesheet leaves the page
canvas to the host: apply `--bui-bg`, `--bui-fg`, and `--bui-font-sans` to
your app shell for matching backgrounds, text, and typography.

Buttons and single-line fields share minimum heights. Override `--bui-height-sm`
and `--bui-height-md` on a parent to change both together (defaults: 2rem and
2.25rem). Buttons also support `--bui-height-xs` and `--bui-height-lg`. On
coarse pointers, `--bui-touch` sets a 2.75rem floor. Use `--bui-inset` for
horizontal padding in cards and dialog sections, and `--bui-stack` for the
vertical gap in card content.

For library changes, put utility literals in the component's `#[el]` or
`#[class]` attributes. Shared tokens and utility aliases live in
`crates/bluth_ui/build/theme.rs`. Rules that need selectors such as sibling
combinators or pseudo-elements live beside their component in `src/<module>/style.rs`
and are included by the build script.

## License

MIT
