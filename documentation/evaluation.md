# Comparing Python boundary checks

The two rules belong together because a repeated group of arguments can
include a value that is already too broad. In
[conflict.py](../tests/fixtures/warning/conflict.py), both helpers receive
`options, package, version`. Only `_show` reads `options.format` and only
`_save` reads `options.folder`. KT102 takes precedence over grouping these
three arguments. The [revised calls](../tests/fixtures/good/conflict.py)
supply the individual fields. Neither rule asks to reverse that change.

## What changed on 36 checkouts

The release binary produced eight recommendations on version 0.1.0.
The revised rules produced one on the same scan targets. All eight
original findings were KT102. Manual review favored one edit.

| Pattern | 0.1.0 | Revised | Review |
| --- | ---: | ---: | --- |
| Two helpers read different parts of a report | 1 | 0 | Keep the report intact. Each helper chooses fields at runtime. |
| Four tests call the same pair of result accessors | 4 | 0 | Keep the accessors. They hide how results are represented. |
| Two pairs of checks inspect contracts or module rules | 2 | 0 | Keep the objects. Expanding each call would spread knowledge of their fields. |
| Six validators each read a separate configuration section | 1 | 1 | Consider passing the section each validator owns. Check optional values and validation order. |

These are the cases used to choose the new thresholds. They check that
the change addresses known noise. They cannot estimate precision on unseen
projects. Neither version found KT101 in the sample. Adjacent forwarded
parameters are covered by [a constructed example](../tests/fixtures/warning/coordinates.py).
Evidence for using this rule in required CI remains limited.

We ran `keep-together --isolated --no-inline-ignores --json PATH` on Windows.
The sample includes 30 local Python checkouts and the source directories
of CPython v3.13.2, Django 5.2, Flask 3.1.0, pandas v2.2.3, pytest 8.3.5
and Requests v2.32.3. The six tagged checkouts exclude test and tests
directories. Three local runs needed narrower scopes because of invalid
Python or template placeholders. One excludes tests and imports_example.py,
one excludes tests, and one excludes templates. All other local scans
include tests. Local working trees and ignore files can change.

## Tested on the same examples

We ran each tool on separate [warning](../tests/fixtures/warning)
and [good](../tests/fixtures/good) versions of the three files listed below on Windows. The table gives
the actual findings by warning file. All four runs were silent on the good files.

| Tool and configuration | package.py | search.py | conflict.py |
| --- | --- | --- | --- |
| [PyExamine 0.2.3](https://pypi.org/project/code-quality-analyzer/0.2.3/), bundled settings | None | None | None |
| PyExamine with a three-parameter threshold | Data Clumps | None | Data Clumps |
| [colint 0.33.0](https://pypi.org/project/colint/0.33.0/), API-002 including private functions | None | None | None |
| keep-together 0.1.0 | KT101 | KT102 | KT102 only |

For PyExamine we ran `analyze_code_quality DIRECTORY --type code` in Python
3.12. For the second run we passed `--config` with a copy of the bundled
YAML, changing only `DATA_CLUMPS_THRESHOLD.value` from 6 to 3. It correctly
identified the repeated signatures for both pairs of helpers. Use it for
a broad inventory of repeated parameter groups.

For colint we ran `colint --config colint.toml DIRECTORY` with
`api002_skip_private_definitions = false` and `select = ["API-002"]` under
`[lint]`. [API-002](https://github.com/ColinKennedy/colint/blob/master/docs/rules/API-002.md)
covers a single lookup inside a function. In
[search.py](../tests/fixtures/warning/search.py), `_collect` forwards its
input and `_search` reads two fields. Running `keep-together DIRECTORY`
traces both reads back to the caller and identifies the separate format
field used by `_render`.

## Other approaches reviewed

[Data clumps research](https://link.springer.com/article/10.1007/s42979-025-04461-9)
studies recurring groups of fields and parameters.
[PHPTramp](https://packagist.org/packages/phptramp/phptramp) tracks
*tramp data*, parameters forwarded through intermediate PHP methods.
[CodeQL for Python](https://codeql.github.com/docs/codeql-language-guides/analyzing-data-flow-in-python/)
provides the pieces to write custom data-flow queries. We reviewed those
descriptions without running the tools.

We built a small Rust analyzer because both decisions use the same call
sites. It can compare a common origin with the fields each consumer reads
and choose one recommendation. The search found no ready-made Python
check that makes that choice. These examples exercise rule selection only.
They do not establish how often the advice helps on other projects or
whether a coding agent produces better edits with it.
