# bluth_ui

Typed controls for server-rendered Bluth applications.

Add `bluth` and `bluth_ui` to your dependencies. Serve `bluth_ui::STYLESHEET`
once and load Datastar for reactive controls. The optional `bluth_assets`
crate bundles the runtime and can include the stylesheet in a hashed asset.

Supply typed keys from the surrounding component's signals. The application
owns state and validation policy; controls own DOM relationships and actions.

```rust
use bluth::{Route, Signals, datastar::signals};
use bluth_ui::{Card, CardContent, InputKind, Popover, Switch, ValidatedField};

#[derive(Default, Signals)]
struct Preferences {
    email: String,
    error: String,
    options: bool,
    enabled: bool,
}

#[derive(Route)]
#[route(POST "/validate")]
struct ValidateUrl;

let email = ValidatedField {
    kind: InputKind::Email,
    ..ValidatedField::new("Email", Preferences::EMAIL, Preferences::ERROR, ValidateUrl)
};
let options = Popover::new(Preferences::OPTIONS, "Options",
    Switch::new(Preferences::ENABLED, "Notifications"));
let content = CardContent::new((email, options));
let card = Card::from((content, signals(Preferences::default())));
assert!(card.to_string().contains("data-bind=\"email\""));
```

Use `new` for the required values and Rust struct update for overrides.
For components with a single optional attribute slot, `from` takes the same
arguments followed by the extra attributes in a tuple.

### Local and server-backed suggestions

```rust
use bluth::{Route, SignalKey};
use bluth_ui::{Autocomplete, Suggestion};

#[derive(Route)]
#[route(POST "/airports")]
struct AirportsUrl;

let options = ["Economy", "Business"].map(Suggestion);
let cabin = Autocomplete::new("Cabin class", SignalKey::new("_cabin"), options);
let airport = Autocomplete::remote("Departure airport", SignalKey::new("_airport"), AirportsUrl);
```

The remote field sends just its query. Return a Datastar patch of
`Suggestions` with the same key, the original query and the matching items.
See the [gallery source](https://github.com/jasonrm/bluth/tree/v0.7.0/crates/bluth_docs/src/ui/gallery)
for the complete handler and other examples.
