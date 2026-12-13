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
.bui-skeleton { background: var(--bui-skeleton, var(--bui-secondary)); }
@media (prefers-reduced-motion: no-preference) {
  .bui-skeleton {
    --base: var(--bui-skeleton, var(--bui-secondary));
    --shine: var(--bui-skeleton-highlight, color-mix(in srgb, var(--base), var(--bui-fg) 14%));
    background: linear-gradient(100deg, var(--base) 44%, var(--shine) 50%, var(--base) 56%)
      0 0 / 100vw 100% fixed;
    animation: bui-shimmer 1.6s linear infinite;
  }
}
@keyframes bui-shimmer { to { background-position-x: 100vw; } }
"#;
