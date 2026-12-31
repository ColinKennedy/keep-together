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
    assert_eq!(results.len(), 5);
    let codes: Vec<_> = results
        .iter()
        .map(|f| f["code"].as_str().unwrap())
        .collect();
    assert_eq!(codes, ["KT102", "KT101", "KT101", "KT102", "KT102"]);
    assert_eq!(results[1]["line"], 1);
    assert_eq!(results[2]["line"], 2);
    assert_eq!(results[4]["line"], 2);
    assert!(results[4]["message"].as_str().unwrap().contains("line 8"));
    let msg = results[3]["message"].as_str().unwrap();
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

#[test]
fn text_indents_every_detail_and_keeps_the_header_separate() {
    for case in ["package", "search"] {
        let path = format!("tests/fixtures/warning/{case}.py");
        let readme = include_str!("../README.md").replace("\r\n", "\n");
        let example = readme
            .split_once(&format!("$ keep-together {path}\n"))
            .unwrap()
            .1
            .split_once("\n```")
            .unwrap()
            .0;
        let (header, details) = example.split_once('\n').unwrap();
        assert!(header.ends_with(if case == "package" {
            "warning KT101"
        } else {
            "warning KT102"
        }));
        assert!(
            details
                .lines()
                .all(|line| line.starts_with("    ") && line.len() <= 80)
        );
        for strict in [false, true] {
            let mut command = Command::new(env!("CARGO_BIN_EXE_keep-together"));
            if strict {
                command.arg("--strict");
            }
            let output = command.arg(&path).output().unwrap();
            assert_eq!(output.status.code(), Some(i32::from(strict)));
            let expected = if strict {
                example.replace(": warning KT", ": error KT")
            } else {
                example.to_owned()
            };
            assert_eq!(
                String::from_utf8(output.stdout).unwrap(),
                format!("{expected}\n")
            );
        }
    }
}

#[test]
fn pyproject_matches_files_directories_and_recursive_globs() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::write(
        root.join("pyproject.toml"),
        r#"
[tool.keep-together]
exclude = ["generated"]

[tool.keep-together.lint.per-file-ignores]
"src/package.py" = ["KT101"]
"src/legacy" = ["KT"]
"tests/**/test_*.py" = ["KT102"]
"#,
    )
    .unwrap();
    let group = include_str!("fixtures/warning/package.py");
    let split = include_str!("fixtures/warning/search.py");
    for (relative, source) in [
        ("src/generated/deep/invalid.py", "invalid ("),
        ("src/package.py", group),
        ("src/legacy/deep/render.py", split),
        ("tests/test_root.py", split),
        ("tests/unit/internal/test_search.py", split),
        ("tests/unit/test_group.py", group),
        ("src/nested/package.py", group),
        ("tests/unit/search.py", split),
    ] {
        let file = root.join(relative);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, source).unwrap();
    }
    let output = run(&["--strict", root.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let results: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(results.len(), 3);
    for (result, path, code) in [
        (&results[0], "src/nested/package.py", "KT101"),
        (&results[1], "tests/unit/search.py", "KT102"),
        (&results[2], "tests/unit/test_group.py", "KT101"),
    ] {
        assert_eq!(result["code"], code);
        assert_eq!(
            std::path::Path::new(result["path"].as_str().unwrap()),
            root.join(path)
        );
    }
}

#[test]
fn ignoring_one_example_keeps_the_next_unsuppressed_caller() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("example.py");
    let source = include_str!("fixtures/warning/validators.py");
    fs::write(
        &path,
        source.replacen(
            "_check_paths(config)",
            "_check_paths(config)  # noqa: KT102",
            1,
        ),
    )
    .unwrap();
    let out = run(&["--strict", path.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    let reports: Vec<Value> = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0]["line"], 8);
    assert!(
        !reports[0]["message"]
            .as_str()
            .unwrap()
            .contains("also passed")
    );
}

#[test]
fn independently_used_or_reordered_parameters_stay_separate() {
    let source = include_str!("fixtures/warning/coordinates.py");
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("example.py");
    for variant in [
        source.replace("return _distance(x, y, z)", "return _distance(x, z, y)"),
        source.replace("return _distance", "print(z)\n    return _distance"),
        source.replace("return _distance", "x += 1\n    return _distance"),
    ] {
        fs::write(&path, variant).unwrap();
        assert!(run(&["--strict", path.to_str().unwrap()]).status.success());
    }
}
