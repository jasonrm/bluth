Derives [`Html`] and [`core::fmt::Display`] for typed HTML and SVG struct and enum components.

```rust
#[derive(bluth::Element)]
#[el(li, class = "item")]
struct Item {
    #[el(span)]
    text: &'static str,
}
assert_eq!(
    Item { text: "a < b" }.to_string(),
    r#"<li class="item"><span>a &lt; b</span></li>"#
);
```

When a named struct has defaults, `new` takes its required fields in declaration
order. If exactly one type parameter is omitted by `new`, defaults to `()`, and
appears only as the type of one defaulted field, `From` also accepts the required
values followed by that field. This lets the caller supply typed attributes or
content without spelling out every default. `#[el(no_new)]` opts out of both.

```rust
use bluth::{Attrs, Element, attr};

#[derive(Element)]
#[el(button, type = "button")]
struct Action<A: Attrs = ()> {
    #[attr]
    #[default(())]
    attrs: A,
    #[el]
    label: &'static str,
    #[attr(disabled)]
    #[default(false)]
    disabled: bool,
}
let plain = Action::new("Save");
let labeled = Action { disabled: true, ..Action::from(("Save", attr::title("Save draft"))) };
assert!(labeled.to_string().contains(r#"title="Save draft""#));
```

Compile-time contracts:

Named field missing explicit role:
```rust,compile_fail
#[derive(bluth::Element)] #[el(div)] struct Bad { x: String }
```
Unknown HTML tag:
```rust,compile_fail
#[derive(bluth::Element)] #[el(dv)] struct Bad;
```
Invalid custom element names:
```rust,compile_fail
#[derive(bluth::Element)] #[el(custom = "nohyphen")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(custom = "Bad-Case")] struct Bad;
```
Void element with children (struct or stacked):
```rust,compile_fail
#[derive(bluth::Element)] #[el(input)] struct Bad { #[el] x: String }
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(div)] struct Bad { #[el(input)] x: String }
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(div)] struct Bad { #[el(input)] #[el(span)] x: () }
```
Unknown attribute and per-tag HTML5 contracts:
```rust,compile_fail
#[derive(bluth::Element)] #[el(div, clas = "x")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(a, herf = "/")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(div, href = "/")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(a, disabled = true)] struct Bad;
```
Invalid attribute literal values:
```rust,compile_fail
#[derive(bluth::Element)] #[el(button, type = "submt")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(input, type = "emial")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(form, method = "pst")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(img, loading = "lazzy")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(a, target = "_blnak")] struct Bad;
```
Raw Datastar attributes rejected:
```rust,compile_fail
#[derive(bluth::Element)] #[el(button, data-on:click = "@get('/x')")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(input, data-bind = "foo")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(form, data-signals = "{}")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(pre, data-json-signals = "{}")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(div, data-on-signal-patch = "x")] struct Bad;
```
Boolean attribute contracts:
```rust,compile_fail
#[derive(bluth::Element)] #[el(button, disabled = "false")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(button)] struct Bad { #[attr(disabled)] d: String }
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(button, disabled)] struct Bad;
```
Duplicate attributes:
```rust,compile_fail
#[derive(bluth::Element)] #[el(a, href = "/a", href = "/b")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(a, href = "/a")] struct Bad { #[attr(href)] h: &'static str }
```
Legacy `#[attr(name?)]` rejected cleanly:
```rust,compile_fail
#[derive(bluth::Element)] #[el(a)] struct Bad { #[attr(title?)] t: Option<&'static str> }
```
`doctype` only allowed on `html`:
```rust,compile_fail
#[derive(bluth::Element)] #[el(div, doctype)] struct Bad;
```
Attribute without tag:
```rust,compile_fail
#[derive(bluth::Element)] #[attr(class = "x")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] enum Bad { #[attr(class = "x")] A }
```
```rust,compile_fail
#[derive(bluth::Element)] struct Bad { #[attr] a: () }
```
`#[data]` contracts:
```rust,compile_fail
#[derive(bluth::Element)] #[el(div, id = text)] struct Bad { #[el] text: &'static str }
```
```rust,compile_fail
#![deny(unused_variables)]
#[derive(bluth::Element)] #[el(div)] struct Bad { #[data] unused: u32 }
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(div)] struct Bad(#[data] u32);
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(div)] struct Bad { #[data] #[el] x: u32 }
```
Duplicate item `#[el(...)]` and unions rejected:
```rust,compile_fail
#[derive(bluth::Element)] #[el(div)] #[el(span)] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] union Bad { a: u32 }
```
`#[derive(Route)]` contracts:
```rust,compile_fail
#[derive(bluth::Route)] #[route(GET "/users/{id}")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Route)] #[route(GET "/users")] struct Bad { id: u32 }
```
```rust,compile_fail
#[derive(bluth::Route)] #[route(BREW "/coffee")] struct Bad;
```
Compound `when(...)` and boolean `#[class(...)]` contracts on `#[derive(Element)]`:
```rust,compile_fail
#[derive(bluth::Element)] #[el(div, when(flag: true) => "x")] struct Bad(bool);
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(div, when(missing: true) => "x")] struct Bad { #[class(true = "a")] flag: bool }
```
```rust,compile_fail
#[derive(bluth::Element)] struct Bad { #[class(true = "a")] flag: bool }
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(button)] struct Bad { #[attr(type)] #[class(true = "a")] kind: &'static str }
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(div)] struct Bad { #[class(true = "a")] s: &'static str }
```
```rust,compile_fail
#[derive(bluth::Element)] #[el(div)] struct Bad { #[el] #[class(true = "a")] flag: bool }
```
