# Reviewing data passed across Python calls

The scanner parses each UTF-8 Python file with Ruff. It indexes module-level
functions and resolves simple positional calls by name to private helpers
in the same file. It counts reads and assignments, records which argument
slot each variable fills and tracks attribute reads. A location after a
callee name is the line of the call.

## Evidence and arbitration

- KT101 starts with three or more names unpacked from one call or a run
  of [adjacent positional parameters](../../tests/fixtures/warning/coordinates.py).
  The names
  must appear together in the same contiguous order at every read and reach
  at least two distinct helpers. Each corresponding parameter must be read
  and never rebound. A separate use of one value cancels the suggestion.
- KT102 starts at a parameter or a local assigned once with at least two
  distinct private callees. Two direct helpers may simply represent different
  views of a [domain object](../../tests/fixtures/good/domain.py). A finding
  requires three or more distinct helpers, at least one further forwarding
  step, or a valid KT101 candidate containing the object. Each tracked value must be forwarded directly or used
  solely for attribute reads. Leaf consumers must read pairwise disjoint
  sets of fields. Unknown calls, overlapping fields and direct method calls
  on the tracked object stop the trace. The search allows up to 12 edges
  per path and 32 leaves per candidate.
- Within a caller, KT102 claims its call sites first. Any subsequent
  suggestion touching one of those calls is discarded, even if the first
  suggestion is suppressed. In [this example](../../tests/fixtures/warning/conflict.py)
  grouping all three values would force the display helper to depend on
  storage options. Passing the individual fields removes both signals.
  An already named result whose consumers read the same fields stays quiet.

Within a file, findings share a recommendation when the rule, group size,
private helper names and argument positions match. The earliest unsuppressed
example supplies the detailed evidence. A list of other source lines points
to [additional callers](../../tests/fixtures/warning/validators.py).
Ignoring one caller leaves the others visible.

## Limits

This is syntactic evidence. A read in one branch counts even if another
branch never uses that parameter. Aliases, mutation, module-level rebinding,
dynamic dispatch and external callers can invalidate a recommendation.
Check property side effects, access order, exceptions and other callers
before changing an interface. Keep an existing domain object if it already
expresses the right concept.

The index skips decorated functions, variadic and keyword-only signatures,
duplicate definitions, nested definitions, lambdas, local imports, global
or nonlocal declarations, match and try statements in a function. Calls
must supply all arguments positionally. Discovery respects standard ignore
files and skips hidden entries, venv, node_modules, target and __pycache__.

## Policy

The nearest pyproject.toml with tool settings wins, up to the repository root.
Patterns containing slashes are relative to the configuration directory.
A basename also matches directories at any depth.

```toml
[tool.keep-together]
exclude = ["generated"]

[tool.keep-together.lint]
select = ["KT"]

[tool.keep-together.lint.per-file-ignores]
"legacy" = ["KT102"]
"tests/fixtures" = ["KT"]
```

Use `--config FILE` for a fixed policy, `--isolated` to skip discovery,
`--ignore KT101` to suppress a rule or `--exclude generated` to skip a path.
Put `# noqa: KT101` or `# keep-together: ignore[KT101]` on the reported line
or immediately above it. KT101 anchors at the assignment or function definition. KT102 anchors at the first forwarding call.
Use `--no-inline-ignores` to audit suppressed findings.
