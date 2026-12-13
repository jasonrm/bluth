use bluth::datastar::text;
use bluth::{Element, Html, RawExpr, SignalKey, Signals};
use bluth_ui::{
    CheckboxField, Collapsible, ControlSize, ControlStyle, Field, FieldHint, InputKind,
    NumberInput, Select, SelectOption, SliderInput, TextInput, Textarea, ValidatedField,
};

#[derive(Signals)]
struct Report {
    name: String,
    format: String,
    days: i64,
}

#[derive(Element)]
#[el(div, class = "flex flex-col gap-4")]
struct Fields<C: Html> {
    #[attr(signals)]
    report: Report,
    #[el]
    controls: C,
    #[el(
        output,
        class = "flex flex-wrap gap-2 text-bui-sm text-bui-muted [overflow-wrap:anywhere]"
    )]
    summary: Summary,
}

#[derive(Element)]
struct Summary {
    #[el(span, text(Report::NAME))]
    name: (),
    #[el(span, text(Report::FORMAT))]
    format: (),
    #[el(span, text(Report::DAYS))]
    days: (),
    #[el]
    unit: &'static str,
}

#[derive(Element)]
#[el(div, class = "grid grid-cols-1 sm:grid-cols-2 gap-4")]
struct Grid<C: Html>(C);

// Datastar keeps underscore-prefixed inputs local, even during other previews' requests.
fn controls() -> impl Html {
    let small = ControlStyle {
        size: ControlSize::Sm,
        ..ControlStyle::default()
    };
    let email = ValidatedField {
        kind: InputKind::Email,
        placeholder: Some("name@example.com"),
        ..ValidatedField::new(
            "Email",
            SignalKey::new("_email"),
            SignalKey::new("_error"),
            RawExpr("$_error = el.validity.typeMismatch ? 'Enter a valid email address.' : ''"),
        )
    };
    Grid((
        Field::new(
            "Small text",
            TextInput {
                style: small,
                placeholder: Some("Project"),
                ..TextInput::new(SignalKey::new("_project"))
            },
        ),
        Field::new(
            "Small number",
            NumberInput {
                style: small,
                min: Some(0),
                ..NumberInput::new(SignalKey::<i64>::new("_limit"))
            },
        ),
        email,
        Field::new(
            "Password (disabled)",
            TextInput {
                kind: InputKind::Password,
                disabled: true,
                placeholder: Some("Not editable"),
                ..TextInput::new(SignalKey::new("_password"))
            },
        ),
        [
            ("Search", InputKind::Search, "_search"),
            ("Phone", InputKind::Tel, "_phone"),
            ("Website", InputKind::Url, "_website"),
        ]
        .map(|(label, kind, key)| {
            Field::new(
                label,
                TextInput {
                    kind,
                    ..TextInput::new(SignalKey::new(key))
                },
            )
        }),
        Field::new(
            "Small select",
            Select {
                style: small,
                ..Select::new(
                    SignalKey::new("_interval"),
                    (
                        SelectOption::new("daily", "Daily"),
                        SelectOption::new("weekly", "Weekly"),
                    ),
                )
            },
        ),
        Field::new("Notes", Textarea::new(SignalKey::new("_notes"))),
        CheckboxField::new(SignalKey::new("_headings"), "Include column headings"),
    ))
}

pub(super) fn preview() -> impl Html {
    let report = Report {
        name: "Traffic".into(),
        format: "CSV".into(),
        days: 7,
    };
    let name = Field {
        hint: Some(FieldHint("Used as the export filename.")),
        ..Field::new("Report name", TextInput::new(Report::NAME))
    };
    let format = Select::new(
        Report::FORMAT,
        (
            SelectOption::new("CSV", "CSV"),
            SelectOption::new("JSON", "JSON"),
        ),
    );
    let fields = Fields {
        report,
        controls: (
            name,
            Field::new("Format", format),
            SliderInput::new("Days to include", Report::DAYS, 1, 30),
        ),
        summary: Summary::new("days"),
    };
    (
        fields,
        Collapsible::new("Compare input types and validation", controls()),
    )
}
