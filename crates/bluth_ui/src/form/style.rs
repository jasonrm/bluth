pub const RULES: &str = r#"
.bui-form[aria-busy="true"] button[type="submit"] { opacity: 0.6; cursor: progress; }
.bui-input-transition::placeholder { color: var(--bui-fg-subtle); opacity: 1; }
.bui-input-transition[aria-invalid="true"] { border-color: var(--bui-danger); }
.bui-select {
  appearance: none;
  -webkit-appearance: none;
  padding-right: 2rem;
  background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='12' viewBox='0 0 24 24' fill='none' stroke='%23a1a1aa' stroke-width='2.25' stroke-linecap='round' stroke-linejoin='round'%3E%3Cpath d='m7 15 5 5 5-5'/%3E%3Cpath d='m7 9 5-5 5 5'/%3E%3C/svg%3E");
  background-repeat: no-repeat;
  background-position: right 0.625rem center;
}
.bui-checkbox input[type="checkbox"] {
  width: 1rem;
  height: 1rem;
  accent-color: var(--bui-primary);
  cursor: pointer;
}
@media (pointer: coarse) {
  :is(input, select, textarea).bui-input-transition, input.bui-focus[type="search"] {
    font-size: max(1rem, 16px);
  }
}
.bui-slider-number { width: 5rem; }
.bui-check-card {
  --check: var(--bui-check-size, 1.5em);
  --gap: var(--bui-check-gap, .25em);
  --r: calc(var(--check) / 2 + var(--gap));
  --cut: calc(var(--r) * sqrt(2));
  position: relative;
  display: flex;
  cursor: pointer;
  min-width: 0;
}
.bui-check-card > input {
  position: absolute;
  z-index: 1;
  margin: 0;
  inset: var(--gap) auto auto var(--gap);
  font: inherit;
  width: var(--check);
  height: var(--check);
  accent-color: var(--bui-primary);
  cursor: inherit;
}
.bui-check-card > span {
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
.bui-check-card > input:checked + span {
  border-color: var(--bui-primary);
  background-color: var(--bui-selected);
}
/* Keep the notch and its border in engines without rounded polygons. */
@supports not (border-shape: polygon(round 1px, 0 0, 100% 0, 0 100%)) {
  .bui-check-card > input + span {
    --notch: var(--cut);
    --edge: var(--bui-control-border);
    background-image: radial-gradient(circle at var(--r) var(--r),
      var(--edge) var(--notch), transparent calc(var(--notch) + 1px));
    background-origin: border-box;
    mask-image: radial-gradient(circle at var(--r) var(--r),
      transparent calc(var(--notch) - 1px), black var(--notch));
  }
  .bui-check-card > input:checked + span { --edge: var(--bui-primary); }
}
.bui-check-card:has(:disabled) { cursor: not-allowed; opacity: .55; }
.bui-check-card:has(:focus-visible) { outline: 2px solid var(--bui-ring); outline-offset: 4px; border-radius: var(--r); }
@media (forced-colors: none) {
  .bui-check-card > input {
    appearance: none;
    border: 1px solid var(--bui-control-border);
    border-radius: 50%;
    background: var(--bui-surface);
    display: grid;
    place-items: center;
  }
  .bui-check-card > input:focus-visible { outline: none; }
  .bui-check-card > input:checked { background: var(--bui-primary); border-color: transparent; }
  .bui-check-card > input:checked::after {
    content: "";
    width: calc(var(--check) * .44);
    height: calc(var(--check) * .24);
    border: solid var(--bui-primary-fg);
    border-width: 0 0 calc(var(--check) * .1) calc(var(--check) * .1);
    transform: translateY(-12%) rotate(-45deg);
  }
}
"#;
