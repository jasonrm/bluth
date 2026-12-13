use bluth::Html;
use bluth_ui::{Badge, Card, CardContent, CardDescription, CardHeader, CardTitle, Collapsible};

pub(super) fn preview() -> impl Html {
    Card::new((
        CardHeader::new(CardTitle("Daily export"), Badge::new("CSV")),
        CardContent::new((
            CardDescription("Runs at 06:00 UTC each morning."),
            Collapsible::new(
                "Included columns",
                "Date, page path, visits and unique visitors.",
            ),
        )),
    ))
}
