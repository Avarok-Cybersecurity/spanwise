# 01 Interface

## What is matched

The public interface of the Python package [portion 2.6.4](https://pypi.org/project/portion/2.6.4/)
(LGPL-3.0-or-later): every name in `portion.__all__`, `Bound`, and the submodules `const`,
`interval`, `func`, `io`, `dict` and `api` with the names user code imports from them. "Matched"
means the same names, signatures and defaults, the same results (down to the `repr`, and down to
which of several equal bound objects a result keeps), the same exception types and, where the
message is interface rather than Python's own wording, the same messages and warnings.

Migration is one import:

```diff
- import portion as P
+ import spanwise as P
```

## Where it is specified

[`docs/spec/`](../spec/) is a black-box specification written before any code: the API
(01-api*.md), the set-algebra and comparison semantics (02*.md), `IntervalDict` (03), the string
and data formats (04), observed edge cases (05*.md), 4,297 recorded behaviours
(`golden.jsonl`) and how portion's own suite is run (`test-suite.md`). Item-by-item status is in
[COMPAT.md](../COMPAT.md).

## Subclass hooks

portion lets a subclass of `Interval` change how atomics are created (`from_atomic`) and when two
atomics merge (`_mergeable`); `AbstractDiscreteInterval` and `create_api` are built on that. The
hooks are called at the points the specification lists (docs/spec/01d-api-io-ext.md), so
discrete intervals, clamped intervals and custom `IntervalDict` classes behave as they do with
portion. Classes that override neither hook take the native path.

## What differs

Every difference is a row in COMPAT.md with the test that pins it. In short: `__version__` is
spanwise's own; module and class `__module__` names say `spanwise`; and a few operations that
portion cannot perform on bound types defining only `<` and `==` (it also asks for `<=`/`>=`)
succeed in spanwise, which only uses `<` and `==`.
