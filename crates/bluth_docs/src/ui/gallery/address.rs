use bluth::{Html, SignalKey, attr, el};
use bluth_ui::{Field, Select, SelectOption, TextInput};

pub(super) fn preview() -> impl Html {
    // Underscore-prefixed signals stay out of other gallery examples' requests.
    let field = |label: &'static str, key, autocomplete, example, class| Field {
        class,
        ..Field::new(
            label,
            TextInput {
                autocomplete: Some(autocomplete),
                placeholder: Some(example),
                ..TextInput::from((SignalKey::new(key), attr::name(autocomplete)))
            },
        )
    };
    let names = (
        field(
            "First name",
            "_given",
            "given-name",
            "Alex",
            "min-w-0 grow basis-48",
        ),
        field(
            "Last name",
            "_family",
            "family-name",
            "Morgan",
            "min-w-0 grow basis-48",
        ),
    );
    let street = (
        field(
            "Street address",
            "_street",
            "address-line1",
            "123 Maple Street",
            "min-w-0 grow basis-64",
        ),
        field(
            "Apt or suite (optional)",
            "_unit",
            "address-line2",
            "4B",
            "min-w-0 grow basis-44",
        ),
    );
    let city = field(
        "City",
        "_city",
        "address-level2",
        "Portland",
        "min-w-0 grow basis-44",
    );
    let region = el::div(
        attr::class("flex flex-wrap items-end gap-4 min-w-0 grow basis-72"),
        (
            field(
                "State or province",
                "_region",
                "address-level1",
                "Oregon",
                "min-w-0 grow basis-36",
            ),
            field(
                "Postal code",
                "_postal",
                "postal-code",
                "97205",
                "min-w-0 grow basis-28",
            ),
        ),
    );
    let countries = ["United States", "Canada", "Australia", "United Kingdom"]
        .map(|country| SelectOption::new(country, country));
    let country = Select {
        name: Some("country-name"),
        ..Select::from((
            SignalKey::new("_country"),
            countries,
            attr::autocomplete("country-name"),
        ))
    };
    let row = attr::class("flex flex-wrap items-end gap-4");
    (
        el::div(row, names),
        el::div(row, street),
        el::div(row, (city, region)),
        Field::new("Country", country),
    )
}
