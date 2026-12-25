// internal crates
use crate::classifier::*;
use crate::parser::UseStatement;

#[test]
fn classify_std() {
    let config = Config::default();
    let classifier = Classifier::new(&config);
    assert_eq!(classifier.classify(&stmt("std")), ImportGroup::Standard);
    assert_eq!(classifier.classify(&stmt("core")), ImportGroup::Standard);
    assert_eq!(classifier.classify(&stmt("alloc")), ImportGroup::Standard);
}

#[test]
fn classify_internal_builtins() {
    let config = Config::default();
    let classifier = Classifier::new(&config);
    assert_eq!(classifier.classify(&stmt("crate")), ImportGroup::Internal);
    assert_eq!(classifier.classify(&stmt("super")), ImportGroup::Internal);
    assert_eq!(classifier.classify(&stmt("self")), ImportGroup::Internal);
}

#[test]
fn classify_configured_internal() {
    let config = Config {
        internal_crates: vec!["backend_api".to_string(), "device_api".to_string()],
        ..Default::default()
    };
    let classifier = Classifier::new(&config);
    assert_eq!(
        classifier.classify(&stmt("backend_api")),
        ImportGroup::Internal
    );
    assert_eq!(
        classifier.classify(&stmt("device_api")),
        ImportGroup::Internal
    );
}

#[test]
fn classify_external() {
    let config = Config::default();
    let classifier = Classifier::new(&config);
    assert_eq!(classifier.classify(&stmt("tokio")), ImportGroup::External);
    assert_eq!(classifier.classify(&stmt("serde")), ImportGroup::External);
    assert_eq!(classifier.classify(&stmt("axum")), ImportGroup::External);
}

fn stmt(root: &str) -> UseStatement {
    UseStatement {
        text: format!("use {root}::something;\n"),
        line: 1,
        root_crate: root.to_string(),
        sort_key: format!("{root}::something"),
        attrs: vec![],
    }
}
