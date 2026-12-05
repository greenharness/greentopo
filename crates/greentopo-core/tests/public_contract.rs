//! The items other tools build on (SEMANTICS section 15.2), used from outside
//! the crate. If one of these stops compiling or changes meaning, a downstream
//! tool breaks: that is a change to the contract, not a refactor.

use greentopo_core::glob;
use greentopo_core::model::{Finding, Layer};
use greentopo_core::parse::unknown_fields;
use greentopo_core::yaml::{self, Value};

#[test]
fn split_frontmatter_returns_text_start_line_and_body() {
    let (fm, line, body) = yaml::split_frontmatter("---\nid: a\n---\n# T\n").expect("splits");
    assert_eq!(fm, "id: a");
    assert_eq!(line, 2);
    assert_eq!(body, "# T\n");
    assert!(yaml::split_frontmatter("# no front matter\n").is_none());
}

#[test]
fn parse_gives_nodes_with_lines_and_errors_are_values() {
    let n = yaml::parse("id: a\ncode:\n  - src/**\n").expect("parses");
    assert_eq!(n.get("id").and_then(|v| v.as_str()), Some("a"));
    let code = n.get("code").expect("code");
    assert!(matches!(code.value, Value::Seq(_)));
    assert_eq!(code.as_seq().map(<[_]>::len), Some(1));
    let err = yaml::parse("a: [unclosed\n").expect_err("a bad construct is an error value");
    let _: yaml::YamlError = err;
}

#[test]
fn a_finding_can_be_built_from_outside_the_crate() {
    let f: Finding = Finding::new(Layer::A, "key-unknown", "unknown key").at("features/a.md", 3);
    assert_eq!(f.check, "key-unknown");
    assert_eq!(f.file.as_deref(), Some("features/a.md"));
    assert_eq!(f.line, Some(3));
}

#[test]
fn unknown_fields_reports_each_unknown_key_with_its_line() {
    let n = yaml::parse("id: a\nbogus: 1\n").expect("parses");
    let mut out = Vec::new();
    unknown_fields(&n, &["id", "code"], "feature", "features/a.md", &mut out);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].line, Some(2));
    assert!(out[0].message.contains("bogus"));
    let scalar = yaml::parse("x\n");
    if let Ok(s) = scalar {
        let mut none = Vec::new();
        unknown_fields(&s, &["id"], "feature", "f.md", &mut none);
        assert!(none.is_empty());
    }
}

#[test]
fn glob_matches_is_segment_wise() {
    assert!(glob::matches(
        "crates/relais/src/runner/**",
        "crates/relais/src/runner/a.rs"
    ));
    assert!(!glob::matches(
        "crates/relais/src/runner/**",
        "crates/relais/src/learn/a.rs"
    ));
    assert!(!glob::matches("", "a"));
}
