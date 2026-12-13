use axum::{Router, response::IntoResponse};
use bluth::datastar::{ActionOptions, ActionRequest, PatchElements, SignalFilter};
use bluth::{Endpoint, Html, Route, Signal, SignalKey, Signals, attr, el};
use bluth_ui::{Autocomplete, Lookup, Suggestion, Suggestions};

#[derive(Route)]
#[route(POST "/ui/gallery/airports")]
struct AirportsUrl;

#[derive(Signals)]
struct Flight {
    #[signal(name = "_airport")]
    airport: String,
}

pub(super) fn preview() -> impl Html {
    let cabins = ["Economy", "Premium economy", "Business", "First class"];
    let cabin = Autocomplete {
        class: "grow basis-40",
        placeholder: Some("Choose a cabin"),
        ..Autocomplete::new(
            "Cabin class",
            SignalKey::new("_cabin"),
            cabins.map(Suggestion),
        )
    };

    // Only this request receives the airport query.
    let request = ActionRequest::new(
        AirportsUrl,
        ActionOptions {
            filter_signals: SignalFilter {
                include: Some("^_airport$"),
                exclude: Some("^$"),
            },
            ..ActionOptions::default()
        },
    );
    let results = Suggestions {
        key: Flight::AIRPORT,
        query: String::new(),
        items: (),
    };
    let airport = Autocomplete {
        class: "grow basis-64",
        placeholder: Some("Try London or SFO"),
        ..Autocomplete::from((
            "Departure airport",
            Flight::AIRPORT,
            results,
            Lookup(request),
        ))
    };
    el::div(
        attr::class("flex flex-wrap items-start gap-4"),
        (cabin, airport),
    )
}

async fn airports(Signal(Flight { airport }): Signal<Flight>) -> impl IntoResponse {
    let airports = [
        "Amsterdam (AMS)",
        "Atlanta (ATL)",
        "Boston (BOS)",
        "Chicago O’Hare (ORD)",
        "London Gatwick (LGW)",
        "London Heathrow (LHR)",
        "London Stansted (STN)",
        "Los Angeles (LAX)",
        "New York JFK (JFK)",
        "New York LaGuardia (LGA)",
        "Paris Charles de Gaulle (CDG)",
        "Portland (PDX)",
        "San Francisco (SFO)",
        "Seattle (SEA)",
        "Tokyo Haneda (HND)",
        "Tokyo Narita (NRT)",
        "Toronto (YYZ)",
    ];
    let term = airport.trim().to_lowercase();
    let items = airports
        .into_iter()
        .filter(|name| !term.is_empty() && name.to_lowercase().contains(&term))
        .take(6)
        .map(Suggestion)
        .collect::<Vec<_>>();
    PatchElements::new(Suggestions {
        key: Flight::AIRPORT,
        query: airport,
        items,
    })
}

pub(super) fn router() -> Router {
    Endpoint::<AirportsUrl>::router(airports)
}
