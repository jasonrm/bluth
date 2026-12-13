use bluth::datastar::{Event, On, init};
use bluth::{Element, Html, RawExpr};

/// A wrapping group of native buttons. Each direct child is a separator group.
/// Tab enters at the last focused action; arrows skip disabled actions.
#[derive(Element)]
#[el(
    div,
    role = "toolbar",
    class = "bui-toolbar",
    init(RawExpr(Self::ENTRY)),
    On::new(Event::Keydown, RawExpr(Self::KEYS)),
    On::new(Event::Custom("focusin"), RawExpr(Self::ENTRY)),
    On::new(Event::Custom("transitionend"), RawExpr(Self::WARM)),
    On::new(Event::Custom("pointerleave"), RawExpr("delete el.dataset.warm"))
)]
pub struct Toolbar<C: Html> {
    #[attr(aria-label)]
    pub label: &'static str,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub items: C,
}

impl<C: Html> Toolbar<C> {
    const ENTRY: &'static str = r#"
const buttons = el.querySelectorAll('button:enabled')
const active = el.querySelector('button:focus') ?? buttons[0]
for (const button of buttons) button.tabIndex = button === active ? 0 : -1"#;
    const KEYS: &'static str = r#"
if (evt.target.matches('button') && !evt.altKey && !evt.ctrlKey && !evt.metaKey) {
  const buttons = [...el.querySelectorAll('button:enabled')]
  const i = buttons.indexOf(evt.target)
  const next = {ArrowLeft: buttons.at(i-1), ArrowRight: buttons[i+1] ?? buttons[0],
                Home: buttons[0], End: buttons.at(-1)}[evt.key]
  if (next instanceof HTMLButtonElement) { evt.preventDefault(); next.focus() }
}"#;
    // Only arm the group when a hint actually appears, not on a fly-by.
    const WARM: &'static str = r#"
if (evt.propertyName === 'opacity' && evt.target.matches('[role=tooltip]') && el.matches(':hover')) el.dataset.warm = ''"#;
}

/// A short visual hint. The wrapped control still needs its own accessible name.
/// Pointer hints follow the cursor; keyboard hints stay anchored to the control.
#[derive(Element)]
#[el(span, class = "bui-hint",
    On::new(Event::Custom("pointermove"), RawExpr(Self::POSITION)),
    On::new(Event::Custom("pointerleave"), RawExpr("delete el.dataset.dismissed")),
    On::new(Event::Custom("focusout"), RawExpr("delete el.dataset.dismissed")),
    On {window: true, ..On::new(Event::Keydown, RawExpr(Self::ESCAPE))})]
pub struct Tooltip<C: Html> {
    #[el]
    pub trigger: C,
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el(span, role = "tooltip")]
    pub label: &'static str,
}

impl<C: Html> Tooltip<C> {
    const POSITION: &'static str = r#"
const tip = el.lastElementChild
const half = tip.offsetWidth / 2 + 6
tip.style.setProperty('--tip-x', Math.max(half, Math.min(innerWidth - half, evt.clientX)) + 'px')
tip.style.setProperty('--tip-y', (evt.clientY > tip.offsetHeight + 16 ? evt.clientY - tip.offsetHeight - 14 : evt.clientY + 18) + 'px')"#;
    const ESCAPE: &'static str = r#"
if (evt.key === 'Escape' && el.matches(':hover, :focus-within')) el.dataset.dismissed = ''"#;
}
