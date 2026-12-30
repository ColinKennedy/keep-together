# keep-together

Review how values travel between Python functions. This Rust CLI reports
one recommendation per call boundary and leaves edits to the reviewer.

## KT101 · Keep a package together

[Before](tests/fixtures/warning/package.py), both helpers depend on the
same three values in the same positional order.

```python
def report(lookup):
    name, version, location = lookup()
    _display(name, version, location)
    return _key(name, version, location)
```

```console
$ keep-together tests/fixtures/warning/package.py
tests/fixtures/warning/package.py:2: warning KT101
    name, version, location come from one call and travel together to
    _display:3, _key:4.
    Consider an existing named result.
    Check positional order and test each consumer.
```

[After](tests/fixtures/good/package.py), the helpers read fields by name.
This assumes `lookup()` returns a named result, such as a `NamedTuple`.
If it returns a plain tuple, update the producer and check its callers first.

```python
def report(lookup):
    package = lookup()
    _display(package)
    return _key(package)
```

KT101 also checks [adjacent function parameters](tests/fixtures/warning/coordinates.py)
when every use passes the same group unchanged to two or more helpers.

## KT102 · Give each helper only the fields it uses

[Before](tests/fixtures/warning/search.py), search and rendering both
receive the entire options object.

```python
def run(options):
    results = _collect(options)
    return _render(options, results)


def _collect(request):
    return _search(request)


def _search(query):
    return (query.paths, query.recursive)


def _render(settings, results):
    return (settings.format, results)
```

```console
$ keep-together tests/fixtures/warning/search.py
tests/fixtures/warning/search.py:2: warning KT102
    run(options) -> _collect:2 -> _search:7 reads paths, recursive.
    run(options) -> _render:3 reads format.
    Pass each consumer only its fields, keeping related values together.
    Check access timing and test each path.
```

[After](tests/fixtures/good/search.py), `options.search` holds the paths
and recursion flag. The renderer receives just the format and results.

```python
def run(options):
    results = _collect(options.search)
    return _render(options.format, results)


def _render(output_format, results):
    return (output_format, results)
```

Two helpers reading different fields directly is common for a single
[domain object](tests/fixtures/good/domain.py). KT102 looks for a forwarding
step like `_collect`, at least three distinct helpers, or a conflict with KT101.
Repeated calls to the same helper inputs share one diagnostic per file.

When both rules apply to the [same calls](tests/fixtures/warning/conflict.py),
KT102 takes priority so grouping keeps unrelated fields out of each helper.

## Run locally

Install from the checkout with `pip install .` or `cargo install --path . --locked`.
Run `keep-together src` for advice or `keep-together src --strict --json` in CI.

Exit 0 means the policy passed, 1 means findings under `--strict`, and 2
indicates an input, configuration or analysis failure.

See [scope and configuration](documentation/designs/analysis.md),
[tool comparison](documentation/evaluation.md) and
[packaging](documentation/designs/releases.md).

## Ignore one recommendation

Put the comment on the reported line or immediately above it. KT101 points
to the unpacking assignment or function definition. KT102 points to the first forwarding call.

```python
name, version, location = lookup()  # noqa: KT101
results = _collect(options)  # keep-together: ignore[KT102]
```

Both forms accept either code. Use `--no-inline-ignores` to audit comments,
`--ignore KT102` for one run, or [per-file ignores](documentation/designs/analysis.md#policy)
for a persistent exception.

In `pyproject.toml`, a directory covers its descendants. Paths containing
`/` are relative to the configuration file. Use `*` within a path component
and `**` across directories.

```toml
[tool.keep-together]
exclude = ["generated"]

[tool.keep-together.lint.per-file-ignores]
"src/package.py" = ["KT101"]
"src/legacy" = ["KT"]
"tests/**/test_*.py" = ["KT102"]
```
