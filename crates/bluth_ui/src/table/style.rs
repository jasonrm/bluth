pub const RULES: &str = r#"
.bui-sort button::after { content: "⇅" / ""; }
.bui-sort[aria-sort="ascending"] button::after { content: "↑" / ""; }
.bui-sort[aria-sort="descending"] button::after { content: "↓" / ""; }
.bui-sort[aria-sort] { color: var(--bui-ring); }
.bui-tbody { font-variant-numeric: tabular-nums; }
.bui-tbody > tr:has(.bui-selection:checked) { background: var(--bui-selected); }
.bui-tbody > tr + tr { border-top: 1px solid var(--bui-border); }
"#;
