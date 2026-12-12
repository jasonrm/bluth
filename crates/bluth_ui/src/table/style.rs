pub const RULES: &str = r#"
.bui-sort button::after { content: "⇅" / ""; }
.bui-sort[aria-sort="ascending"] button::after { content: "↑" / ""; }
.bui-sort[aria-sort="descending"] button::after { content: "↓" / ""; }
.bui-tbody > tr + tr { border-top: 1px solid var(--bui-border); }
"#;
