# Sources

Everything in this specification comes from the sources below. The subject is PyPI
`portion` 2.6.4 (LGPL-3.0-or-later); the specification is written for an independent
MIT OR Apache-2.0 implementation, and all prose is the spec author's own wording.

## Read

1. **Installed distribution metadata** — `portion-2.6.4.dist-info/METADATA` (name,
   version, licence, `Requires-Python >=3.10`, `Requires-Dist: sortedcontainers~=2.4`,
   long description = README) and `RECORD` (file names only). A copy was kept in the
   spec author's working directory (not published).
2. **README.md and CHANGELOG.md** at tag 2.6.4 (also in the sdist and on PyPI): API
   documentation, examples (used as behaviour to verify, paraphrased, never copied as
   prose), version history.
3. **`pyproject.toml`** at the tag: packaging, dev dependency group, pytest `addopts`.
   **`.github/workflows/test.yaml`**: CI matrix and test command. **`.python-version`**.
4. **Runtime introspection** of the installed package in an isolated venv
   (`python3 -I`, CPython 3.13.3): `dir()`, `__all__`, `__doc__` of every public object
   (lab `docstrings.txt`), `inspect.signature`, `__module__`, `__slots__`, `type()`/MRO
   names, `repr`s, exception types and messages, warnings.
5. **Black-box behaviour**: probe scripts `probe1.txt`–`probe21.txt` (expression
   evaluator `ev.py`), randomised model checks `hyp_cmp.py`, `hyp_merge.py`,
   `hyp_pred.py`, `hyp_replace.py`, `hyp_dict.py` (each model reported 0 mismatches
   against the package), `hooks.py` (subclass hooks), `gen_golden.py` (golden corpus),
   `gen_edges.py` (05/05b listings), `perf/bench2.py` (timings).
6. **Test suite, black box**: test file names (sdist listing and GitHub trees API at the
   tag, names only), `pytest --collect-only` ids, pass/fail/skip results, and runtime
   instrumentation (an import hook recording which modules/attributes test modules
   import, a profiler recording which package callables are entered from test frames, a
   warning counter). Lab `instr/`.
7. **GitHub issue threads** (titles and descriptions as published on GitHub) — #20, #21,
   #49, #50, #73, #91, #104, #105, #107, #108, #112, #115 — for performance reports and
   the #115 combine report. Only the reporters' prose and reproducer snippets were used
   (reproducers were re-run black-box); no linked diffs were opened.
8. **`git ls-remote`** of https://github.com/AlexandreDecan/portion for the tag → commit
   mapping.
9. **Structure reference only**: the file layout of another project's black-box
   specification (no content relevant to portion).

## Not read

- Implementation source of portion in any form: the `portion/*.py` files in
  site-packages, in the sdist, in the GitHub repository, or on any web page rendering
  them; compiled `.pyc` files; pull-request diffs (including #104, #105, #107, #108).
- Test source: the contents of `tests/*.py` (file names, collected ids and run results
  only). One line of `tests/test_doc.py` was incidentally displayed inside a pytest
  failure traceback while the README was missing from the lab directory; only the
  observable behaviour it implies (the README path relative to `tests/`, and the doctest
  globals) is described, in my own words.
- No code from any source was pasted into this specification. Names of public API
  members, parameter names and exact error/warning message strings are reproduced
  because they are interface. Internal names that appear here (`_PInf`, `_NInf`,
  `Atomic`, `_klass`, `_step`, `_incr`, `_decr`, `_mergeable`, `_intervals`) are
  visible through runtime introspection, the public documentation or the tests' imports,
  and are needed for compatibility.

## Clean-room statement

The specification describes behaviour observed from outside and documented publicly. It
does not describe how portion is implemented internally beyond what is observable
(for example, call order of user callbacks, identity of returned value objects, and
which helper a subclass hook receives); where several internal designs would produce the
same observations, the text specifies only the observations.
