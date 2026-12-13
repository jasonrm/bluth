// Save next to build.rs, then declare `mod punched;` in build.rs.
// AssetBuild: append_css: vec![bluth_ui::STYLESHEET.into(), punched::RULES.into()],
// Apply with CheckboxField { class: "punched", ..CheckboxField::new(key, label) }.
pub const RULES: &str = r#"
.punched {
  --check: var(--punch-size, 1.5em);
  --gap: var(--punch-gap, .25em);
  --r: calc(var(--check) / 2 + var(--gap));
  --cut: calc(var(--r) * sqrt(2));
  position: relative;
  display: flex;
  align-items: stretch;
  color: inherit;
  font-size: inherit;
  min-width: 0;
}
.punched > input {
  position: absolute;
  z-index: 1;
  margin: 0;
  inset: var(--gap) auto auto var(--gap);
  font: inherit;
  width: var(--check);
  height: var(--check);
}
.punched > span {
  flex: 1;
  padding: calc(var(--r) * 2 + .75em) 1em 1em;
  background: var(--bui-surface);
  border: 1px solid var(--bui-control-border);
  border-radius: var(--r);
  overflow-wrap: anywhere;
  border-shape: polygon(round var(--r),
    0 var(--cut), var(--cut) calc(var(--cut) * 2), calc(var(--cut) * 2) var(--cut),
    var(--cut) 0, 100% 0, 100% 100%, 0 100%);
}
.punched > input:checked + span {
  border-color: var(--bui-primary);
  background-color: var(--bui-selected);
}
/* Keep the notch and its border in engines without rounded polygons. */
@supports not (border-shape: polygon(round 1px, 0 0, 100% 0, 0 100%)) {
  .punched > input + span {
    --notch: var(--cut);
    --edge: var(--bui-control-border);
    background-image: radial-gradient(circle at var(--r) var(--r),
      var(--edge) var(--notch), transparent calc(var(--notch) + 1px));
    background-origin: border-box;
    mask-image: radial-gradient(circle at var(--r) var(--r),
      transparent calc(var(--notch) - 1px), black var(--notch));
  }
  .punched > input:checked + span { --edge: var(--bui-primary); }
}
.punched:has(:focus-visible) { outline: 2px solid var(--bui-ring); outline-offset: 4px; border-radius: var(--r); }
@media (forced-colors: none) {
  .punched > input {
    appearance: none;
    border: 1px solid var(--bui-control-border);
    border-radius: 50%;
    background: var(--bui-surface);
    display: grid;
    place-items: center;
  }
  .punched > input:focus-visible { outline: none; }
  .punched > input:checked { background: var(--bui-primary); border-color: transparent; }
  .punched > input:checked::after {
    content: "";
    width: calc(var(--check) * .44);
    height: calc(var(--check) * .24);
    border: solid var(--bui-primary-fg);
    border-width: 0 0 calc(var(--check) * .1) calc(var(--check) * .1);
    transform: translateY(-12%) rotate(-45deg);
  }
}
"#;
