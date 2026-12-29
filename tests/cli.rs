use serde_json::Value;
use std::{
    fs,
    process::{Command, Output},
};
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_keep-together"))
        .arg("--json")
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn both_rules_and_one_winner_per_boundary() {
    let out = run(&["tests/fixtures/warning"]);
    assert!(out.status.success());
    let results: Vec<Value> = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(results.len(), 3);
    assert_eq!(results[0]["code"], "KT102");
    assert_eq!(results[1]["code"], "KT101");
    assert_eq!(results[1]["line"], 2);
    assert_eq!(results[2]["code"], "KT102");
    let msg = results[2]["message"].as_str().unwrap();
    assert!(msg.contains("_collect:2 -> _search:7 reads paths, recursive"));
    assert!(msg.contains("_render:3 reads format"));
    assert_eq!(
        run(&["--strict", "tests/fixtures/warning"]).status.code(),
        Some(1)
    );
}

#[test]
fn edits_do_not_trigger_the_other_rule() {
    let out = run(&["--strict", "tests/fixtures/good"]);
    assert!(out.status.success());
    assert_eq!(String::from_utf8(out.stdout).unwrap().trim(), "[]");
}

#[test]
fn inline_ignores_are_scoped_to_the_reported_line_and_rule() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sample.py");
    let file = path.to_str().unwrap();
    for (sample, anchor, code, other) in [
        (
            include_str!("fixtures/warning/package.py"),
            "name, version, location = lookup()",
            "KT101",
            "KT102",
        ),
        (
            include_str!("fixtures/warning/search.py"),
            "results = _collect(options)",
            "KT102",
            "KT101",
        ),
        (
            include_str!("fixtures/warning/conflict.py"),
            "_show(options, package, version)",
            "KT102",
            "KT101",
        ),
    ] {
        let check = |source: &str, extra: &[&str], visible: bool| {
            fs::write(&path, source).unwrap();
            let mut args = vec!["--strict", file];
            args.extend_from_slice(extra);
            let output = run(&args);
            assert_eq!(
                output.status.code(),
                Some(i32::from(visible)),
                "{source} {extra:?} {output:?}"
            );
            let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
            assert_eq!(findings.len(), usize::from(visible));
            if visible {
                assert_eq!(findings[0]["code"], code);
            }
        };
        for comment in [
            format!("# noqa: {code}"),
            format!("# keep-together: ignore[{code}]"),
        ] {
            let trailing = sample.replacen(anchor, &format!("{anchor}  {comment}"), 1);
            check(&trailing, &[], false);
            check(&trailing, &["--no-inline-ignores"], true);
            check(&trailing.replace(code, other), &[], true);
            check(
                &sample.replacen(anchor, &format!("{comment}\n    {anchor}"), 1),
                &[],
                false,
            );
            check(&format!("{comment}\n{sample}"), &[], true);
        }
        check(sample, &["--ignore", code], false);
        check(sample, &["--ignore", other], true);
    }
}

#[test]
fn configuration_and_failure_modes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sample.py");
    let file = path.to_str().unwrap();
    fs::write(&path, "invalid (").unwrap();
    assert_eq!(run(&[file]).status.code(), Some(2));
    fs::write(
        dir.path().join("pyproject.toml"),
        "[tool.keep-together.lint.per-file-ignores]\n'sample.py' = ['KT']",
    )
    .unwrap();
    assert!(run(&[file]).status.success());
    assert_eq!(run(&["--isolated", file]).status.code(), Some(2));
}

#[test]
fn uncertain_or_independent_flows_abstain() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("example.py");
    let group = include_str!("fixtures/warning/package.py");
    let split = include_str!("fixtures/warning/search.py");
    for example in [
        group.replace("= lookup()", "= lookup()\n    version = str(version)"),
        group.replace("def report(lookup)", "def report(lookup, _display)"),
        group.replace("return (name, version, location)", "return name"),
        split.replace(
            "results = _collect(options)",
            "results = (_collect(options), _collect(options))",
        ),
        split.replace("settings.format", "settings.paths"),
        split.replace("settings.format", "settings"),
        split.replace("settings.format", "settings.format()"),
        split.replace("return _search(request)", "return _collect(request)"),
    ] {
        fs::write(&path, example).unwrap();
        assert!(run(&["--strict", path.to_str().unwrap()]).status.success());
    }
}
