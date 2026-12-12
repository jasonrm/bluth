// Display utilities would otherwise override the browser's hidden rule.
pub const RULES: &str = r#"
.bui-command[hidden], .bui-command-group[hidden], .bui-command-empty[hidden] { display: none; }
"#;
