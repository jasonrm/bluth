use bluth::datastar::text;
use bluth::{Assign, Element, Html, Signals};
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

#[derive(Element)]
struct Reset {
    #[el(span, aria-hidden = "true", class = "text-lg")]
    icon: &'static str,
    #[el(span, class = "sr-only")]
    label: &'static str,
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
        ..Button::action(
            Assign(Draft::STATUS, "Unpublished"),
            Reset {
                icon: "↺",
                label: "Reset draft",
            },
        )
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
