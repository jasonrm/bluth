pub const RULES: &str = r#"
.bui-chevron::-webkit-details-marker { display: none; }
.bui-chevron::after {
  content: "";
  width: 0.4375rem;
  height: 0.4375rem;
  border-right: 1.5px solid var(--bui-fg-muted);
  border-bottom: 1.5px solid var(--bui-fg-muted);
  transform: rotate(45deg);
  transition: transform 140ms ease;
}
details[open] > .bui-chevron::after { transform: rotate(-135deg); }
@media (prefers-reduced-motion: reduce) { .bui-chevron::after { transition: none; } }
"#;
