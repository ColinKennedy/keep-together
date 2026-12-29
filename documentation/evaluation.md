# Comparing Python boundary checks

The two rules belong together because a repeated group of arguments can
include a value that is already too broad. In
[conflict.py](../tests/fixtures/warning/conflict.py), both helpers receive
`options, package, version`. Only `_show` reads `options.format` and only
`_save` reads `options.folder`. KT102 takes precedence over grouping these
three arguments. The [revised calls](../tests/fixtures/good/conflict.py)
supply the individual fields. Neither rule asks to reverse that change.

## Tested on the same examples

We ran each tool on separate copies of the three [warning](../tests/fixtures/warning)
and three [good](../tests/fixtures/good) files on Windows. The table gives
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
