use std::fmt;

use bluth::datastar::{Event, IntoAction, On, bind, effect};
use bluth::{Attrs, Element, Html, RawExpr, SignalExpr, SignalKey};

// Keep real button focus and native Tab/Enter handling. Do not steal editing
// keys from the search input or intercept an IME confirmation. A nonempty
// search input otherwise consumes Escape before the dialog sees it.
const NAVIGATION: &str = r#"
const plain = !evt.isComposing && !evt.altKey && !evt.ctrlKey && !evt.metaKey && !evt.shiftKey;
if (plain && evt.key === 'Escape' && evt.target.matches('input[type=search]') && evt.target.value) {
  const dialog = el.closest('dialog[open]');
  if (dialog?.requestClose) {
    evt.preventDefault();
    dialog.requestClose();
  }
} else if (plain && ['ArrowDown', 'ArrowUp', 'Home', 'End', 'Enter'].includes(evt.key)) {
  const input = el.querySelector('input[type=search]');
  const items = [...el.querySelectorAll('.bui-command:enabled')].filter(item => item.getClientRects().length);
  const index = items.indexOf(evt.target);
  if (input === evt.target && evt.key === 'Enter') {
    evt.preventDefault();
    items[0]?.click();
  } else if (items.length && (index >= 0 || input === evt.target)) {
    const next = {
      ArrowDown: items[index + 1] ?? input,
      ArrowUp: index < 0 ? items.at(-1) : items[index - 1] ?? input,
      Home: index >= 0 && items[0],
      End: index >= 0 && items.at(-1)
    }[evt.key];
    if (next) {
      evt.preventDefault();
      next.focus();
    }
  }
}"#;

struct CommandFilter(SignalKey<String>);

impl SignalExpr for CommandFilter {
    fn write_expr(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "const query = ${}.trim().toLowerCase();", self.0.name)?;
        f.write_str(
            r#"for (const item of el.querySelectorAll('.bui-command')) {
  item.hidden = !item.textContent.toLowerCase().includes(query);
}
for (const group of el.querySelectorAll('.bui-command-group')) {
  group.hidden = !group.querySelector('.bui-command:not([hidden])');
}
el.querySelector('.bui-command-empty').hidden = !!el.querySelector('.bui-command:not([hidden])');"#,
        )
    }
}

/// A searchable list of native actions. Arrow keys move real focus, Enter
/// activates the first match from the input, and Escape belongs to the dialog.
#[derive(Element)]
#[el(
    div, no_new,
    On::new(Event::Keydown, RawExpr(NAVIGATION)),
    effect(CommandFilter(self.input.query)),
    class = "self-start mx-auto mt-[min(14vh,6rem)] w-[calc(100%_-_2rem)] max-w-[36rem] max-h-[70dvh] flex flex-col rounded-bui-lg border \
        border-solid border-bui bg-bui-surface-solid text-bui-fg \
        [box-shadow:0_24px_64px_rgba(0,0,0,0.65)] overflow-hidden"
)]
pub struct CommandPanel<C: Html> {
    #[el]
    pub input: CommandInput,
    #[el]
    pub list: CommandList<C>,
    #[el]
    pub empty: CommandEmpty,
}

impl<C: Html> CommandPanel<C> {
    pub fn new(query: SignalKey<String>, items: C) -> Self {
        Self {
            input: CommandInput::new(query),
            list: CommandList::new(items),
            empty: CommandEmpty("No matching commands"),
        }
    }
}

#[derive(Element)]
#[el(div, class = "flex items-center bui-border-b py-0 px-3.5")]
pub struct CommandInput<A: Attrs = ()> {
    #[data]
    pub query: SignalKey<String>,
    #[data]
    #[default("Search commands")]
    pub label: &'static str,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[data]
    #[default(Some("Search commands"))]
    pub placeholder: Option<&'static str>,
    #[data]
    #[default(true)]
    pub autofocus: bool,
    #[data]
    #[default(())]
    pub attrs: A,
    #[el(
        input,
        type = "search", aria-label = label,
        class = "w-full h-11 [border:0] [background:transparent] text-bui-fg \
            [font-family:inherit] text-bui-sm bui-focus [--bui-focus-offset:-3px] \
            placeholder:[color:var(--bui-fg-subtle)]",
        autocomplete = "off",
        spellcheck = "false",
        placeholder = placeholder,
        autofocus = *autofocus,
        bind(*query), attrs
    )]
    #[default(())]
    pub input: (),
}

#[derive(Element)]
#[el(
    div,
    class = "flex-auto overflow-y-auto p-1.5 flex flex-col gap-1",
    role = "group"
)]
pub struct CommandList<C: Html, A: Attrs = ()> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[attr]
    #[default(())]
    pub attrs: A,
    #[el]
    pub items: C,
}

#[derive(Element)]
#[el(div, class = "bui-command-group flex flex-col gap-0.5", role = "group", aria-label = self.heading)]
pub struct CommandGroup<C: Html> {
    #[el(
        div,
        class = "pt-1.5 px-2 pb-1 text-bui-xxs font-semibold uppercase tracking-[0.05em] \
        text-bui-subtle"
    )]
    pub heading: &'static str,
    #[el]
    pub items: C,
}

#[derive(Element)]
#[el(
    button,
    type = "button",
    class = "bui-command bui-sm flex items-center justify-between gap-2 w-full [border:0] rounded-bui-sm py-2 px-2.5 \
    text-bui-fg [font-family:inherit] text-bui-sm text-left cursor-pointer \
    bui-focus [--bui-focus-offset:-2px] hover:[background:var(--bui-secondary)] \
    focus-visible:[background:var(--bui-secondary)] disabled:opacity-50 [background:transparent]"
)]
pub struct CommandItem<C: Html = &'static str, A: Attrs = ()> {
    #[attr(disabled)]
    #[default(false)]
    pub disabled: bool,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[attr]
    #[default(())]
    pub attrs: A,
    #[el]
    pub label: C,
}

impl<C: Html, R: IntoAction> CommandItem<C, On<R>> {
    pub const fn action(action: R, label: C) -> Self {
        Self {
            disabled: false,
            class: "",
            attrs: On::new(Event::Click, action),
            label,
        }
    }
}

#[derive(Element)]
#[el(
    p,
    role = "status",
    class = "bui-command-empty m-0 py-6 px-4 text-center text-bui-compact text-bui-subtle"
)]
pub struct CommandEmpty<C: Html = &'static str>(pub C);
