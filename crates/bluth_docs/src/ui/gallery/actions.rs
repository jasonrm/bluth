use bluth::datastar::text;
use bluth::{Assign, Element, Html, Signals};
use bluth_ui::{Button, ButtonVariant};

use super::Line;

#[derive(Signals)]
struct Draft {
    status: String,
}

#[derive(Element)]
#[el(div, class = "flex flex-col gap-3")]
struct EditorActions<C: Html> {
    #[attr(signals)]
    draft: Draft,
    #[el]
    buttons: C,
    #[el(output, class = "text-bui-sm text-bui-muted", text(Draft::STATUS))]
    status: (),
}

pub(super) fn preview() -> impl Html {
    let buttons = Line((
        Button::action(Assign(Draft::STATUS, "Published"), "Publish"),
        Button {
            variant: ButtonVariant::Outline,
            ..Button::action(Assign(Draft::STATUS, "Draft saved"), "Save draft")
        },
        Button {
            variant: ButtonVariant::DestructiveOutline,
            ..Button::action(Assign(Draft::STATUS, "Archived"), "Archive")
        },
        Button {
            disabled: true,
            ..Button::new("Locked")
        },
    ));
    EditorActions::new(
        Draft {
            status: "Unpublished".into(),
        },
        buttons,
    )
}
