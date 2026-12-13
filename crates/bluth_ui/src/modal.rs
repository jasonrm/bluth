use crate::{BorrowedAction, ButtonSize, ButtonVariant};
use bluth::datastar::{Event, IntoAction, On, PatchElements, Target, init, preserve_attr};
use bluth::{Element, Html, RawExpr};
use std::fmt;

/// The contents of a confirmation form. The safe action gets initial focus;
/// only the submit button triggers the enclosing form's action.
#[derive(Element)]
#[el(
    div,
    class = "bui-confirmation flex flex-wrap justify-end gap-2 bui-inset py-5"
)]
pub struct Confirmation<C: Html, D: IntoAction> {
    #[el(div, class = "w-full mb-2 [overflow-wrap:anywhere]")]
    pub message: C,
    #[data]
    pub dismiss: D,
    #[data]
    #[default(ButtonVariant::Primary)]
    pub variant: ButtonVariant,
    #[el(button, type = "button", autofocus = true,
        class = ButtonVariant::BASE, class = ButtonVariant::Outline, class = ButtonSize::Md,
        On::new(Event::Click, BorrowedAction(dismiss)))]
    #[default("Cancel")]
    pub cancel: &'static str,
    #[el(button, type = "submit", class = ButtonVariant::BASE, class = variant, class = ButtonSize::Md)]
    pub confirm: &'static str,
}

struct BackdropDismiss<A>(A);

impl<A: IntoAction> IntoAction for BackdropDismiss<A> {
    fn write_action(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("if (evt.target === el) ")?;
        self.0.write_action(f)
    }
}

/// A persistent, named native dialog. Patch the same id with Some(panel) or None.
/// The browser owns top-layer placement, focus containment and restoration.
/// The dismissal action must return the closed state, just like a close button.
///
/// ```
/// use bluth::Route;
/// use bluth_ui::{Dialog, Modal};
///
/// #[derive(Route)]
/// #[route(POST "/close")]
/// struct Close;
///
/// const DETAILS: Dialog<Modal<&str>, Close> = Dialog::new("details", "Details", Close);
/// let initial = DETAILS.to_string();
/// let open = DETAILS.patch(Some(Modal("Status: ready")));
/// let close = DETAILS.patch(None);
/// assert!(open.to_string().contains("Status: ready"));
/// assert!(close.to_string().contains(&initial));
/// ```
///
/// ```compile_fail
/// use bluth::Route;
/// use bluth_ui::{Dialog, Modal, Sheet};
/// #[derive(Route)]
/// #[route(POST "/close")]
/// struct Close;
/// let dialog: Dialog<Modal<&str>, Close> = Dialog::new("details", "Details", Close);
/// dialog.patch(Some(Sheet::new("wrong panel")));
/// ```
#[derive(Element)]
#[el(dialog, no_new, target, aria-label = label, class = "bui-dialog",
    preserve_attr("open"),
    init(RawExpr(if self.content.is_some() { "if (!el.open) el.showModal()" } else { "el.close()" })),
    On::new(Event::Click, BackdropDismiss(BorrowedAction(dismiss))),
    On { prevent: true, ..On::new(Event::Custom("cancel"), BorrowedAction(dismiss)) }
)]
pub struct Dialog<C: Html, R: IntoAction> {
    #[data]
    pub target: Target<Self>,
    #[data]
    pub label: &'static str,
    #[data]
    pub dismiss: R,
    #[el]
    pub content: Option<C>,
}

impl<C: Html, R: IntoAction> Dialog<C, R> {
    pub const fn new(id: &'static str, label: &'static str, dismiss: R) -> Self {
        Self {
            target: Target::new(id),
            label,
            dismiss,
            content: None,
        }
    }

    pub fn patch(self, content: Option<C>) -> PatchElements<Self> {
        PatchElements::new(Self { content, ..self })
    }
}

#[derive(Element)]
#[el(
    div,
    class = "bui-modal box-border m-auto w-[calc(100%_-_2rem)] max-w-[48rem] max-h-[calc(100dvh_-_2rem)] flex flex-col rounded-bui-lg border \
        border-solid border-bui bg-bui-surface-solid text-bui-fg \
        [box-shadow:0_24px_64px_rgba(0,0,0,0.7)] overflow-y-auto"
)]
pub struct Modal<C: Html>(pub C);

/// Shared heading and actions for a modal or a sheet.
#[derive(Element)]
#[el(
    div,
    class = "flex flex-wrap items-center justify-between gap-2 py-4 bui-inset shrink-0 bui-border-b"
)]
pub struct DialogHeader<L: Html, R: Html = ()> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub title: L,
    #[el]
    pub actions: R,
}

#[derive(Element)]
#[el(div, class = "py-4 bui-inset overflow-y-auto flex-auto")]
pub struct DialogBody<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub body: C,
}

#[derive(Element)]
#[el(
    div,
    class = "flex flex-wrap items-center justify-end gap-2 py-3 bui-inset shrink-0 bui-border-t bg-bui-surface-muted"
)]
pub struct DialogFooter<C: Html> {
    #[attr(class)]
    #[default("")]
    pub class: &'static str,
    #[el]
    pub body: C,
}
