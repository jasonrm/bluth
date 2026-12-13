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
/* A single application class can override the layout without a specificity fight. */
:where(.bui-checkbox) {
  display: inline-flex;
  align-items: center;
  gap: .5rem;
  color: var(--bui-fg-muted);
  font-size: .8125rem;
  cursor: pointer;
  user-select: none;
}
:where(.bui-checkbox:has(> input:disabled)) { opacity: .55; cursor: not-allowed; }
:where(.bui-checkbox > input) {
  width: 1rem;
  height: 1rem;
  accent-color: var(--bui-primary);
  cursor: inherit;
}
@media (pointer: coarse) {
  :is(input, select, textarea).bui-input-transition, input.bui-focus[type="search"] {
    font-size: max(1rem, 16px);
  }
}
.bui-slider-number { width: 5rem; }
.bui-suggestion[aria-selected="true"] { background: var(--bui-selected); outline: 1px solid var(--bui-ring); outline-offset: -1px; }
"#;
