use bluth::datastar::text;
use bluth::{Element, Html, Signals};
use bluth_ui::{Field, FieldHint, Select, SelectOption, SliderInput, TextInput};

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
    Fields {
        report,
        controls: (
            name,
            Field::new("Format", format),
            SliderInput::new("Days to include", Report::DAYS, 1, 30),
        ),
        summary: Summary::new("days"),
    }
}
