# keep-together

Review how values travel between Python functions. This Rust CLI reports
one recommendation per call boundary and leaves edits to the reviewer.

Install from the checkout with `pip install .` or `cargo install --path . --locked`.
Run `keep-together src` for advice or `keep-together src --strict --json` in CI.

- **KT101** finds values unpacked together and passed in the same order to
  multiple private helpers. [Before](tests/fixtures/warning/package.py) and
  [after](tests/fixtures/good/package.py) show a package lookup.
- **KT102** follows an object across private calls to consumers that read
  disjoint fields. [Before](tests/fixtures/warning/search.py) and
  [after](tests/fixtures/good/search.py) separate search and rendering.

For example, running `keep-together tests/fixtures/warning/search.py` prints

```text
tests/fixtures/warning/search.py:2: warning KT102 run(options) -> _collect:2 -> _search:7 reads paths, recursive. run(options) -> _render:3 reads format. Pass each consumer only its fields, keeping related values together. Check access timing and test each path.
```

Exit 0 means the policy passed, 1 means findings under `--strict`, and 2
indicates an input, configuration or analysis failure.

See [scope and configuration](documentation/designs/analysis.md),
[tool comparison](documentation/evaluation.md) and
[packaging](documentation/designs/releases.md).

## Ignore one recommendation

Put the comment on the reported line or immediately above it. KT101 points
to the unpacking assignment. KT102 points to the first forwarding call.

```python
name, version, location = lookup()  # noqa: KT101
results = _collect(options)  # keep-together: ignore[KT102]
```

Both forms accept either code. Use `--no-inline-ignores` to audit comments,
`--ignore KT102` for one run, or [per-file ignores](documentation/designs/analysis.md#policy)
for a persistent exception.
