Derives [`Html`] and [`core::fmt::Display`] for typed HTML struct and enum components.

```rust
#[derive(bluth::Element)]
#[element(li)]
#[attr(class = "item")]
struct Item { #[element(span)] text: &'static str }
assert_eq!(Item { text: "a < b" }.to_string(), r#"<li class="item"><span>a &lt; b</span></li>"#);
```

Compile-time contracts:
```rust,compile_fail
#[derive(bluth::Element)] #[element(div)] struct Bad { x: String }
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(div)] struct Bad(String);
```
```rust,compile_fail
#[derive(bluth::Element)] enum Bad { A(String) }
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(dv)] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(custom = "nohyphen")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(custom = "Bad-Case")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(input)] struct Bad { #[element] x: String }
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(div)] struct Bad { #[element(input)] x: String }
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(div)] #[attr(clas = "x")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(a)] #[attr(herf = "/")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(button)] #[attr(data-on:click = "@get('/x')")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(input)] #[attr(data-bind = "foo")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(form)] #[attr(data-signals = "{}")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(button)] #[attr(disabled = "false")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(button)] struct Bad { #[attr(disabled)] d: String }
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(button)] #[attr(disabled)] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(div)] struct Bad { #[element(button)] #[attr(disabled)] b: &'static str }
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(a)] #[attr(href = "/a", href = "/b")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(a)] #[attr(href = "/a")] struct Bad { #[attr(href)] h: &'static str }
```
```rust,compile_fail
#[derive(bluth::Element)] #[attr(class = "x")] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] enum Bad { #[attr(class = "x")] A }
```
```rust,compile_fail
#[derive(bluth::Element)] struct Bad { #[attr] a: () }
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(div)] struct Bad { #[element] #[attr(class = "x")] x: &'static str }
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(div)] #[attr(id = text)] struct Bad { #[element] text: &'static str }
```
```rust,compile_fail
#![deny(unused_variables)]
#[derive(bluth::Element)] #[element(div)] struct Bad { #[data] unused: u32 }
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(div)] struct Bad(#[data] u32);
```
```rust,compile_fail
#[derive(bluth::Element)] enum Bad { A(#[data] u32) }
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(div)] struct Bad { #[data] #[element] x: u32 }
```
```rust,compile_fail
#[derive(bluth::Element)] #[element(div)] #[element(span)] struct Bad;
```
```rust,compile_fail
#[derive(bluth::Element)] union Bad { a: u32 }
```
