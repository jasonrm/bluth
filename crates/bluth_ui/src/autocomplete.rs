use std::{fmt, time::Duration};

use bluth::datastar::{ActionRequest, Event, IntoAction, On, bind, init};
use bluth::{Attrs, Element, Html, MethodRoute, RawExpr, SignalKey};

use crate::ControlStyle;

/// An editable combobox. Supply a unique string key and `Suggestion`s for
/// local filtering. For server matches use [`Autocomplete::remote`].
/// Only nonempty searches reach the server. Accepting a match updates
/// the bound signal without making another request.
///
/// ```
/// use bluth::SignalKey;
/// use bluth_ui::{Autocomplete, Suggestion};
/// let cabins = ["Economy", "Business"].map(Suggestion);
/// let cabin = Autocomplete::new("Cabin class", SignalKey::new("_cabin"), cabins);
/// assert!(cabin.to_string().contains(r#"aria-controls="_cabin-options""#));
/// ```
#[derive(Element)]
#[el(
    div,
    class = "relative flex flex-col gap-1.5 min-w-0",
    init(RawExpr(Self::BEHAVIOR)),
    On::new(Event::Keydown, RawExpr("el.navigate(evt)")),
    On::new(Event::Input, RawExpr("el.edit(evt)")),
    On::new(Event::Click, RawExpr("el.choose(evt)")),
    On::new(Event::Custom("focusout"), RawExpr("el.close()"))
)]
pub struct Autocomplete<C: Html, A: Attrs = ()> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(label, for = query.name, class = "text-bui-xs font-medium text-bui-muted")]
    pub label: &'static str,
    #[data]
    pub query: SignalKey<String>,
    #[data]
    #[default(None)]
    pub placeholder: Option<&'static str>,
    #[data]
    #[default]
    pub style: ControlStyle,
    #[data]
    #[default(())]
    pub attrs: A,
    #[el(input, type = "text", id = query.name, role = "combobox", autocomplete = "off",
        aria-autocomplete = "list", aria-expanded = "false",
        aria-controls = format_args!("{}-options", query.name), placeholder = placeholder,
        class = style, class = "placeholder:[color:var(--bui-fg-subtle)]", bind(*query), attrs)]
    pub input: (),
    #[el(div, role = "listbox", aria-label = self.label, hidden = true,
        id = format_args!("{}-options", query.name),
        On::new(Event::Custom("mousedown"), RawExpr("evt.preventDefault()")),
        class = "absolute left-0 w-full [top:calc(100%_+_0.25rem)] [z-index:30] box-border max-h-48 overflow-y-auto rounded-bui-md border border-solid border-bui-control bg-bui-surface-solid p-1")]
    pub options: C,
    #[el(
        span,
        role = "status",
        class = "empty:hidden text-bui-xs text-bui-muted"
    )]
    pub status: (),
}

impl<R: MethodRoute> Autocomplete<Suggestions<()>, Lookup<R>> {
    /// Send only the bound query to this route after a pause in typing.
    /// Respond with a patch of [`Suggestions`] using the same key and
    /// unmodified input value. The input and its caret stay mounted.
    pub fn remote(label: &'static str, query: SignalKey<String>, route: R) -> Self {
        let results = Suggestions {
            key: query,
            query: String::new(),
            items: (),
        };
        Self::from((label, query, results, Lookup::Query(route)))
    }
}

/// A remote field sends only its query by default. For lookups that also
/// depend on other fields, set `attrs: Lookup::Request(request)` with an
/// explicit signal filter. The request then owns the entire payload.
pub enum Lookup<R: MethodRoute> {
    Query(R),
    Request(ActionRequest<R>),
}

impl<R: MethodRoute> Attrs for Lookup<R> {
    fn write_attrs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        On {
            debounce: Some(Duration::from_millis(200)),
            ..On::new(Event::Custom("lookup"), self)
        }
        .write_attrs(f)
    }
}

impl<R: MethodRoute> IntoAction for &Lookup<R> {
    fn write_action(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Check both sides of the debounce: the user can clear the input,
        // dismiss the popup or keep typing while a response is in flight.
        f.write_str("if (el.pending === evt && el.value === evt.detail) { ")?;
        match self {
            Lookup::Query(route) => write!(
                f,
                "{}('{}', {{payload: {{[el.id]: evt.detail}}}})",
                R::METHOD.datastar_fn(),
                route
            )?,
            Lookup::Request(request) => request.write_action(f)?,
        }
        f.write_str(".finally(() => el.parentElement?.results(evt)) }")
    }
}

/// A text suggestion. The visible text is the value inserted into the field.
#[derive(Element)]
#[el(div, role = "option", aria-selected = "false",
    class = "bui-suggestion rounded-bui-sm py-2 px-2.5 text-bui-sm text-bui-fg cursor-pointer hover:[background:var(--bui-secondary)] [overflow-wrap:anywhere]")]
pub struct Suggestion<T: Html = &'static str>(pub T);

/// Patch this inner group with the exact query that produced the matches.
/// Keeping the input and listbox mounted preserves focus and the caret.
#[derive(Element)]
#[el(div, role = "presentation", id = format_args!("{}-results", key.name))]
pub struct Suggestions<C: Html> {
    #[data]
    pub key: SignalKey<String>,
    #[attr(data-query)]
    pub query: String,
    #[el]
    pub items: C,
}

impl<C: Html, A: Attrs> Autocomplete<C, A> {
    // Popup state belongs to this instance, never to the request payload.
    const BEHAVIOR: &'static str = r#"
const input = el.querySelector('input')
const list = input.nextElementSibling
const status = list.nextElementSibling
const remote = list.firstElementChild?.hasAttribute('data-query')
let active, accepting = false
const highlight = item => {
  active?.setAttribute('aria-selected', 'false')
  active = item
  if (item) {
    item.setAttribute('aria-selected', 'true')
    input.setAttribute('aria-activedescendant', item.id)
    item.scrollIntoView({block:'nearest'})
  } else input.removeAttribute('aria-activedescendant')
}
el.close = () => {
  highlight(null)
  input.pending = null
  list.hidden = true
  status.textContent = ''
  input.setAttribute('aria-expanded', 'false')
}
const open = () => {
  el.close()
  const term = input.value.trim().toLowerCase()
  if (remote && !term) return
  if (remote && list.firstElementChild.dataset.query !== input.value) {
    status.textContent = 'Searching…'
    input.pending = new CustomEvent('lookup', {detail:input.value})
    input.dispatchEvent(input.pending)
    return
  }
  for (const [index, item] of list.querySelectorAll('[role=option]').entries()) {
    item.id = list.id + '-' + index
    item.hidden = !remote && !item.textContent.toLowerCase().includes(term)
  }
  if (list.querySelector('[role=option]:not([hidden])')) {
    list.hidden = false
    input.setAttribute('aria-expanded', 'true')
  } else status.textContent = 'No matches'
}
el.results = event => {
  if (input.pending !== event || input.value !== event.detail) return
  if (list.firstElementChild.dataset.query === event.detail) open()
  else {
    input.pending = null
    status.textContent = 'Suggestions unavailable'
  }
}
el.edit = event => {
  if (event.isComposing) el.close()
  else if (!accepting) open()
}
const accept = option => {
  input.value = option.textContent
  accepting = true
  input.dispatchEvent(new Event('input', {bubbles:true}))
  accepting = false
  el.close()
}
el.choose = event => {
  const option = event.target.closest('[role=option]')
  if (option) accept(option)
  else if (event.target === input && !input.pending) open()
}
el.navigate = event => {
  if (event.isComposing || event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return
  if (event.key === 'Escape' && (!list.hidden || status.textContent)) {
    event.preventDefault()
    event.stopPropagation()
    el.close()
  } else if (event.key === 'Enter' && active) {
    event.preventDefault()
    accept(active)
  } else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
    if (list.hidden && !input.pending) open()
    if (list.hidden) return
    event.preventDefault()
    const items = [...list.querySelectorAll('[role=option]:not([hidden])')]
    const index = items.indexOf(active)
    highlight(event.key === 'ArrowDown' ? items[index+1] ?? items[0] : items.at(index < 0 ? -1 : index-1))
  }
}"#;
}
