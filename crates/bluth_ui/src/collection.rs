//! Independent controls for server-rendered collections. Row identity, ordering
//! and cursors belong to the application, not the presentation layer.
use std::fmt;

use bluth::datastar::{Event, IntoAction, On, attr, effect, text};
use bluth::signal::write_json_value;
use bluth::{AttrValue, Element, Html, SignalExpr, SignalKey, SignalValue};

use crate::{BorrowedAction, ButtonSize, ButtonVariant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    Ascending,
    Descending,
}

impl AttrValue for SortDirection {
    fn write_attr(&self, name: &dyn fmt::Display, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ascending => "ascending",
            Self::Descending => "descending",
        }
        .write_attr(name, f)
    }
}

/// The direction describes the current ordering. The action requests the next one.
#[derive(Element)]
#[el(
    th,
    scope = "col",
    class = "bui-sort py-2.5 px-2 sm:px-4 font-medium whitespace-nowrap"
)]
pub struct SortHeader<R: IntoAction, L: Html = &'static str> {
    #[attr(aria-sort)]
    #[default(None)]
    pub direction: Option<SortDirection>,
    #[el(
        button,
        type = "button",
        class = "bui-focus min-h-6 inline-flex items-center gap-1 cursor-pointer p-0 [border:0] [background:transparent] [font:inherit] [color:inherit] [text-transform:inherit] [letter-spacing:inherit]",
        On::new(Event::Click, BorrowedAction(action))
    )]
    pub label: L,
    #[data]
    pub action: R,
}

/// In-place paging. A missing cursor disables that direction without fabricating a URL.
#[derive(Element)]
#[el(nav, aria-label = "Pagination", class = "flex flex-wrap items-center justify-between gap-2 text-bui-xs text-bui-muted")]
pub struct Pager<R: IntoAction, S: Html = &'static str> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[data]
    pub previous: Option<R>,
    #[el(button, type = "button", class = ButtonVariant::BASE, class = ButtonVariant::Outline,
        class = ButtonSize::Sm, disabled = previous.is_none(),
        previous.as_ref().map(|route| On::new(Event::Click, BorrowedAction(route))))]
    #[default("Previous")]
    pub previous_label: &'static str,
    #[el(span, role = "status")]
    pub summary: S,
    #[data]
    pub next: Option<R>,
    #[el(button, type = "button", class = ButtonVariant::BASE, class = ButtonVariant::Outline,
        class = ButtonSize::Sm, disabled = next.is_none(),
        next.as_ref().map(|route| On::new(Event::Click, BorrowedAction(route))))]
    #[default("Next")]
    pub next_label: &'static str,
}

/// One checkbox controls a set of distinct scalar IDs, not positions. Use
/// `[id]` for a row or the current page's IDs for a tri-state header.
/// IDs travel as escaped JSON in the value attribute, never in executable code.
/// Use strings for IDs outside JavaScript's safe integer range.
///
/// ```
/// use bluth::SignalKey;
/// use bluth_ui::Selection;
/// const SELECTED: SignalKey<Vec<u32>> = SignalKey::new("selected");
/// let row = Selection::new(SELECTED, [42], "Invoice 42");
/// let page = Selection::new(SELECTED, [42, 91], "Select this page");
/// assert!(row.to_string().contains("value=\"[42]\""));
/// assert!(page.to_string().contains("value=\"[42,91]\""));
/// ```
///
/// ```compile_fail
/// use bluth::SignalKey;
/// use bluth_ui::Selection;
/// let selected = SignalKey::<Vec<u32>>::new("selected");
/// let wrong = Selection::new(selected, ["a"], "Select");
/// ```
#[derive(Element)]
#[el(input, type = "checkbox", class = "bui-selection bui-focus h-6 w-6 m-0 cursor-pointer [accent-color:var(--bui-primary)]",
    value = fmt::from_fn(|f| write_json_value(ids.as_ref(), f)),
    disabled = ids.as_ref().is_empty(),
    effect(Checked(*selection)),
    On::new(Event::Custom("datastar-prop-change"), Checked(*selection)),
    On::new(Event::Change, Membership(*selection)))]
pub struct Selection<K: SignalValue<K>, I: AsRef<[K]> = [K; 1], L: AttrValue = &'static str> {
    #[data]
    pub selection: SignalKey<Vec<K>>,
    #[data]
    pub ids: I,
    #[attr(aria-label)]
    pub label: L,
}

impl<K: SignalValue<K>, I: AsRef<[K]>, L: AttrValue> Selection<K, I, L> {
    pub const fn new(selection: SignalKey<Vec<K>>, ids: I, label: L) -> Self {
        Self {
            selection,
            ids,
            label,
        }
    }
}

struct Checked<K>(SignalKey<Vec<K>>);

impl<K> SignalExpr for Checked<K> {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The same DOM node can receive new IDs without a signal change on morph.
        write!(
            f,
            "const ids = JSON.parse(el.value); \
             const n = ids.filter(id => ${}.includes(id)).length; \
             el.checked = n > 0 && n === ids.length; \
             el.indeterminate = n > 0 && n < ids.length",
            self.0.name
        )
    }
}

impl<K> IntoAction for Checked<K> {
    fn write_action(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_expr(f)
    }
}

struct Membership<K>(SignalKey<Vec<K>>);

impl<K> IntoAction for Membership<K> {
    fn write_action(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "const ids = new Set(JSON.parse(el.value)); \
             ${0} = el.checked ? [...new Set([...${0}, ...ids])] : ${0}.filter(id => !ids.has(id))",
            self.0.name
        )
    }
}

struct Count<K>(SignalKey<Vec<K>>);

impl<K> SignalExpr for Count<K> {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${}.length", self.0.name)
    }
}

struct Summary<K>(SignalKey<Vec<K>>);

impl<K> SignalExpr for Summary<K> {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${}.length + ' selected'", self.0.name)
    }
}

/// Disable the whole group natively when nothing is selected.
#[derive(Element)]
#[el(fieldset, class = "m-0 p-0 [border:0] min-w-0 flex flex-wrap items-center gap-2",
    aria-label = "Selection actions", attr("disabled", bluth::Not(Count(*selection))))]
pub struct BulkActions<K, C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[data]
    pub selection: SignalKey<Vec<K>>,
    #[el(span, role = "status", class = "text-bui-xs text-bui-muted", text(Summary(*selection)))]
    pub count: (),
    #[el(div, class = "flex flex-wrap gap-2")]
    pub actions: C,
}
