Derives [`ClassTokens`](crate::ClassTokens) for typed CSS variant enums and composable style structs (CVA-style variants, boolean flags, compound `when(...)` rules, and per-component defaults).

```rust
use bluth::{ClassNames, ClassTokens};

#[derive(Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum Intent {
    #[default]
    #[class("bg-blue-600 text-white")]
    Primary,
    #[class("bg-gray-200 text-gray-900")]
    Secondary,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
pub enum Size {
    #[class("px-2 py-1 text-sm")]
    Small,
    #[default]
    #[class("px-4 py-2 text-base")]
    Medium,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, ClassTokens)]
#[class(
    "font-semibold rounded",
    when(intent: Intent::Primary, disabled: false) => "hover:bg-blue-700",
    when(intent: Intent::Secondary, disabled: false) => "hover:bg-gray-300",
)]
pub struct ButtonStyle {
    pub intent: Intent,
    pub size: Size,
    #[class(true = "opacity-50 cursor-not-allowed")]
    pub disabled: bool,
}

assert_eq!(
    ClassNames(ButtonStyle::default()).to_string(),
    "font-semibold rounded bg-blue-600 text-white px-4 py-2 text-base hover:bg-blue-700"
);
```

Compile-time contracts:

Empty `#[class()]`:
```rust,compile_fail
#[derive(bluth::ClassTokens)] #[class()] struct Bad;
```

`when(...)` requires a struct with named fields:
```rust,compile_fail
#[derive(bluth::ClassTokens)] #[class(when(a: true) => "x")] struct Bad(bool);
```

`when(...)` requires at least one field pattern:
```rust,compile_fail
#[derive(bluth::ClassTokens)] #[class(when() => "x")] struct Bad { a: bool }
```

`when(...)` catches unknown field names and mismatched variant types:
```rust,compile_fail
#[derive(bluth::ClassTokens)] #[class(when(typo: true) => "x")] struct Bad { #[data] flag: bool }
```

```rust,compile_fail
#[derive(bluth::ClassTokens)] enum A { X }
#[derive(bluth::ClassTokens)] enum B { Y }
#[derive(bluth::ClassTokens)] #[class(when(a: B::Y) => "x")] struct Bad { a: A }
```

Field-level `#[class(true = ..., false = ...)]` requires `bool`:
```rust,compile_fail
#[derive(bluth::ClassTokens)] struct Bad { #[class(true = "x")] s: &'static str }
```

Duplicate `true` or `false` arm in field `#[class(...)]`:
```rust,compile_fail
#[derive(bluth::ClassTokens)] struct Bad { #[class(true = "a", true = "b")] flag: bool }
```

`#[data]` cannot be combined with `#[class(...)]` or used on tuple fields:
```rust,compile_fail
#[derive(bluth::ClassTokens)] struct Bad { #[data] #[class(true = "a")] flag: bool }
```

```rust,compile_fail
#[derive(bluth::ClassTokens)] struct Bad(#[data] bool);
```

`no_new` is only allowed on structs:
```rust,compile_fail
#[derive(bluth::ClassTokens)] #[class(no_new)] enum Bad { A }
```

Unions are rejected:
```rust,compile_fail
#[derive(bluth::ClassTokens)] union Bad { a: u32 }
```
