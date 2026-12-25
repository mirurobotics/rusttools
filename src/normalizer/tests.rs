// internal crates
use crate::normalizer::*;

#[test]
fn diagnostics_flag_super_and_split_imports() {
    let uses = [
        stmt(1, "use super::errors::HTTPErr;", "super"),
        stmt(2, "use crate::http::request;", "crate"),
    ];
    let refs = uses.iter().collect::<Vec<_>>();

    let diagnostics = diagnostics(Path::new("daemon/src/http/deployments.rs"), &refs);
    assert_eq!(diagnostics.len(), 3);
    assert_eq!(diagnostics[0].kind, "relative-super-import");
    assert!(diagnostics
        .iter()
        .any(|diagnostic| diagnostic.kind == "split-internal-imports"));
}

#[test]
fn diagnostics_flag_multi_anchor_internal_imports() {
    let uses = [stmt(
        1,
        "use crate::{concurrent_cache_tests, single_thread_cache_tests};",
        "crate",
    )];
    let refs = uses.iter().collect::<Vec<_>>();

    let diagnostics = diagnostics(Path::new("daemon/tests/cache/dir.rs"), &refs);
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].kind, "multi-anchor-internal-import");
}

#[test]
fn normalize_merges_split_internal_imports() {
    let uses = [
        stmt(1, "use crate::filesys::dir::Dir;", "crate"),
        stmt(2, "use crate::filesys::path::PathExt;", "crate"),
        stmt(3, "use crate::filesys::{Overwrite, WriteOptions};", "crate"),
    ];
    let refs = uses.iter().collect::<Vec<_>>();

    let normalized = normalize(Path::new("daemon/src/filesys/file.rs"), &refs);
    assert_eq!(normalized.len(), 1);
    assert_eq!(
        normalized[0].text,
        "use crate::filesys::{Overwrite, WriteOptions, dir::Dir, path::PathExt};\n"
    );
}

#[test]
fn normalize_rewrites_super_imports() {
    let uses = [
        stmt(1, "use super::errors::HTTPErr;", "super"),
        stmt(2, "use super::{request, ClientI};", "super"),
    ];
    let refs = uses.iter().collect::<Vec<_>>();

    let normalized = normalize(Path::new("daemon/src/http/deployments.rs"), &refs);
    assert_eq!(normalized.len(), 1);
    assert_eq!(
        normalized[0].text,
        "use crate::http::{ClientI, errors::HTTPErr, request};\n"
    );
}

#[test]
fn normalize_preserves_aliases_and_self_imports() {
    let uses = [
        stmt(1, "use crate::filesys;", "crate"),
        stmt(2, "use crate::filesys::Overwrite;", "crate"),
        stmt(3, "use crate::services::deployment as dpl_svc;", "crate"),
        stmt(4, "use crate::services::device as dvc_svc;", "crate"),
    ];
    let refs = uses.iter().collect::<Vec<_>>();

    let normalized = normalize(Path::new("daemon/src/server/handlers.rs"), &refs);
    assert_eq!(normalized.len(), 2);
    assert_eq!(
        normalized[0].text,
        "use crate::filesys::{self, Overwrite};\n"
    );
    assert_eq!(
        normalized[1].text,
        "use crate::services::{deployment as dpl_svc, device as dvc_svc};\n"
    );
}

#[test]
fn normalize_renders_every_super_import_form() {
    let cases = [
        ("use super::*;", "use crate::http::*;\n"),
        ("use super::errors::*;", "use crate::http::errors::*;\n"),
        (
            "use super::errors::{HTTPErr, Trace};",
            "use crate::http::errors::{HTTPErr, Trace};\n",
        ),
        (
            "use super::{errors, errors as errs};",
            "use crate::http::{errors, errors as errs};\n",
        ),
        (
            "use super::errors::{Trace, Trace as ErrTrace};",
            "use crate::http::errors::{Trace, Trace as ErrTrace};\n",
        ),
        (
            "use super::{self as web, *};",
            "use crate::http::{self as web, *};\n",
        ),
        ("use super::errors::{self};", "use crate::http::errors;\n"),
        (
            "use super::errors::{self as errs};",
            "use crate::http::errors as errs;\n",
        ),
    ];
    for (source, expected) in cases {
        let import = stmt(1, source, "super");

        let normalized = normalize(Path::new("daemon/src/http/deployments.rs"), &[&import]);

        assert_eq!(normalized.len(), 1, "{source}");
        assert_eq!(normalized[0].text, expected, "{source}");
    }
}

#[test]
fn normalize_keeps_self_first_when_merging() {
    let uses = [
        stmt(1, "use crate::filesys::dir::{self, Dir};", "crate"),
        stmt(2, "use crate::filesys::dir::Entry;", "crate"),
    ];
    let refs = uses.iter().collect::<Vec<_>>();

    let normalized = normalize(Path::new("daemon/src/filesys/file.rs"), &refs);

    assert_eq!(normalized.len(), 1);
    assert_eq!(
        normalized[0].text,
        "use crate::filesys::dir::{self, Dir, Entry};\n"
    );
}

#[test]
fn normalize_keeps_imports_it_cannot_resolve() {
    let cases = [
        ("unparsable", "use super::{errors;", "super"),
        (
            "crate root",
            "use crate::{self as app, http::Client};",
            "crate",
        ),
    ];
    for (name, source, root) in cases {
        let import = stmt(1, source, root);

        let normalized = normalize(Path::new("daemon/src/http/deployments.rs"), &[&import]);

        assert_eq!(normalized.len(), 1, "{name}");
        assert_eq!(normalized[0].text, format!("{source}\n"), "{name}");
    }
}

#[test]
fn normalize_skips_test_super_imports() {
    let uses = [stmt(1, "use super::mock::Helper;", "super")];
    let refs = uses.iter().collect::<Vec<_>>();

    let diagnostics = diagnostics(Path::new("daemon/tests/server/handlers.rs"), &refs);
    let normalized = normalize(Path::new("daemon/tests/server/handlers.rs"), &refs);

    assert!(diagnostics.is_empty());
    assert_eq!(normalized[0].text, "use super::mock::Helper;\n");
}

#[test]
fn diagnostics_skip_unrewritable_super_imports() {
    let uses = [stmt(1, "use super::errors::HTTPErr;", "super")];
    let refs = uses.iter().collect::<Vec<_>>();

    let diagnostics = diagnostics(Path::new("deployments.rs"), &refs);
    assert!(diagnostics.is_empty());
}

#[test]
fn diagnostics_skip_attributed_super_imports() {
    let uses = [UseStatement {
        text: "use super::errors::HTTPErr;\n".to_string(),
        line: 1,
        root_crate: "super".to_string(),
        sort_key: "super::errors::HTTPErr".to_string(),
        attrs: vec!["#[cfg(feature = \"x\")]".to_string()],
    }];
    let refs = uses.iter().collect::<Vec<_>>();

    let diagnostics = diagnostics(Path::new("daemon/src/http/deployments.rs"), &refs);
    let normalized = normalize(Path::new("daemon/src/http/deployments.rs"), &refs);

    assert!(diagnostics.is_empty());
    assert_eq!(
        normalized[0].text,
        "#[cfg(feature = \"x\")]\nuse super::errors::HTTPErr;\n"
    );
}

#[test]
fn normalize_preserves_pub_use_statements() {
    let uses = [UseStatement {
        text: "pub use crate::filesys::PathExt;\n".to_string(),
        line: 1,
        root_crate: "crate".to_string(),
        sort_key: "crate::filesys::PathExt".to_string(),
        attrs: Vec::new(),
    }];
    let refs = uses.iter().collect::<Vec<_>>();

    let normalized = normalize(Path::new("daemon/src/lib.rs"), &refs);
    assert_eq!(normalized.len(), 1);
    assert_eq!(normalized[0].text, "pub use crate::filesys::PathExt;\n");
}

#[test]
fn normalize_preserves_attributed_imports() {
    let uses = [UseStatement {
        text: "use crate::filesys::PathExt;\n".to_string(),
        line: 1,
        root_crate: "crate".to_string(),
        sort_key: "crate::filesys::PathExt".to_string(),
        attrs: vec!["#[cfg(feature = \"test\")]".to_string()],
    }];
    let refs = uses.iter().collect::<Vec<_>>();

    let normalized = normalize(Path::new("daemon/src/lib.rs"), &refs);
    assert_eq!(normalized.len(), 1);
    assert_eq!(
        normalized[0].text,
        "#[cfg(feature = \"test\")]\nuse crate::filesys::PathExt;\n"
    );
}

fn stmt(line: usize, text: &str, root_crate: &str) -> UseStatement {
    UseStatement {
        text: format!("{text}\n"),
        line,
        root_crate: root_crate.to_string(),
        sort_key: text
            .trim()
            .trim_start_matches("use ")
            .trim_start_matches("pub use ")
            .trim_end_matches(';')
            .to_string(),
        attrs: Vec::new(),
    }
}
