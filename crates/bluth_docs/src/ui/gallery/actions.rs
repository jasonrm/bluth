use bluth::datastar::{Event, On, text};
use bluth::{Assign, Element, Html, Signals, attr};
use bluth_ui::{Button, ButtonSize, ButtonVariant, Collapsible};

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
    #[el(div, role = "group", aria-label = "Button variants", class = "flex flex-col gap-3")]
    buttons: C,
    #[el(output, class = "text-bui-sm text-bui-muted", text(Draft::STATUS))]
    status: (),
}

fn sizes() -> impl Html {
    let buttons = [
        (ButtonSize::Xs, "Extra small"),
        (ButtonSize::Sm, "Small"),
        (ButtonSize::Md, "Medium"),
        (ButtonSize::Lg, "Large"),
    ]
    .map(|(size, label)| Button {
        size,
        variant: ButtonVariant::Secondary,
        ..Button::action(Assign(Draft::STATUS, label), label)
    });
    let reset = Button {
        size: ButtonSize::Icon,
        variant: ButtonVariant::Outline,
        title: Some("Reset draft"),
        ..Button::from((
            "↺",
            (
                attr::aria("label", "Reset draft"),
                On::new(Event::Click, Assign(Draft::STATUS, "Unpublished")),
            ),
        ))
    };
    Line((buttons, reset))
}

pub(super) fn preview() -> impl Html {
    let variants = [
        (ButtonVariant::Primary, "Publish", "Published"),
        (ButtonVariant::Secondary, "Preview", "Preview ready"),
        (ButtonVariant::Outline, "Save draft", "Draft saved"),
        (ButtonVariant::Ghost, "Cancel", "Unpublished"),
        (ButtonVariant::Destructive, "Delete", "Deleted"),
        (ButtonVariant::DestructiveOutline, "Archive", "Archived"),
    ]
    .map(|(variant, label, status)| Button {
        variant,
        ..Button::action(Assign(Draft::STATUS, status), label)
    });
    let buttons = Line((
        variants,
        Button {
            disabled: true,
            ..Button::new("Locked")
        },
    ));
    EditorActions::new(
        Draft {
            status: "Unpublished".into(),
        },
        (buttons, Collapsible::new("Compare button sizes", sizes())),
    )
}
