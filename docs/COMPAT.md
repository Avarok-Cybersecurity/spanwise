# Compatibility with portion 2.6.4

spanwise reproduces the public interface of the Python package
[portion 2.6.4](https://pypi.org/project/portion/2.6.4/) (LGPL-3.0-or-later). Every public name of
`portion` and of its submodules has a row here. "Same" means the same name, signature, defaults,
results (down to the `repr` and to which of several equal bound objects is kept), exception types,
and the same messages and warnings where the message is part of the interface.

Migration is one import:

```diff
- import portion as P
+ import spanwise as P
```

Code that imports submodules maps one to one: `portion.interval` → `spanwise.interval`,
`portion.const` → `spanwise.const`, and likewise `func`, `io`, `dict` and `api`.

Evidence: portion's own test suite at tag 2.6.4 (246 tests) runs unmodified against spanwise in CI
(`upstream-suite.yml`, expected 246 passed and nothing else); `tests/test_golden.py` replays the
4,297 recorded behaviours of `docs/spec/golden.jsonl` with none skipped; `tests/test_differential.py`
compares spanwise with portion 2.6.4 on seeded random intervals, operations and `IntervalDict`
sequences; `tests/test_props.py` checks against a reference model written from the specification.

## Module `spanwise` (portion)

| Name | Status | Checked by |
|---|---|---|
| `__all__` | same, same order | golden `const-03664` |
| `Interval`, `AbstractDiscreteInterval`, `IntervalDict` | same (rows below) | upstream suite, golden |
| `closed`, `open`, `openclosed`, `closedopen`, `singleton`, `empty` | same, including `klass=` and its errors | golden `ctor`, `test_constructor_errors` |
| `inf` (`_PInf`, `_NInf`) | same: comparisons with everything, negation, hash, repr, singletons, copy and pickle | golden `const`, upstream `test_const.py` |
| `CLOSED`, `OPEN`, `Bound` | same Enum, `~`, repr, truth-value error | golden `const` |
| `iterate` | same generator, `base`, `reverse`, errors | golden `iterate`, `test_iterate` |
| `to_string`, `from_string` | same regular-expression grammar and errors | golden `to_string`/`from_string`/`roundtrip`, `test_io.py` |
| `to_data`, `from_data` | same | golden `to_data`/`from_data` |
| `create_api` | same module contents; the default module name keeps portion's `portion_<Class>` form | golden `discrete`, `test_create_api_module` |
| `__version__` | differs: spanwise's own version (`0.1.0`) | golden override in `tests/test_golden.py` |
| stray `importlib` attribute | absent | none needed |

## `Interval`

| Item | Status | Notes |
|---|---|---|
| construction from intervals, `from_atomic` (non-`Bound` sides stored as given) | same | `test_from_atomic_keeps_non_bound_sides` |
| `left`, `lower`, `upper`, `right`, `empty`, `atomic`, `enclosure` | same | read-only; deleting one gives PyO3's message `property has no deleter` |
| `|`, `&`, `-`, `~` and `union`, `intersection`, `difference`, `complement` | same | results and surviving bound objects; `test_equal_objects_kept_as_passed` |
| `in` / `contains`, `overlaps`, `adjacent` | same | |
| `<`, `<=`, `>`, `>=` with intervals and (deprecated) values | same, one `DeprecationWarning` per value comparison | `test_value_comparisons_warn_once_each` |
| `==`, `!=`, `hash` | same | |
| `replace`, `apply` | same | `test_replace_and_apply_signatures` |
| `len`, iteration (a generator), indexing and slicing | same messages | `test_iteration_is_a_generator_and_indexing` |
| `repr`, `str`, `format` | same | |
| `__match_args__`, `_intervals` | same | `test_private_intervals_and_match` |
| missing attributes | same: `AttributeError` with an empty message | `test_missing_attribute_has_empty_message` |
| copy, deepcopy, pickle | same round trip; differs in the pickle format (a rebuild function, not slot state), so pickles do not cross between the two libraries | `test_copy_and_pickle` |
| re-initialising with `x.__init__(other)` | differs: has no effect (construction happens in `__new__`); a subclass `__init__` calling `super().__init__(*args)` reaches `object.__init__` | |
| bound types defining only `<` and `==` | differs: difference, `overlaps`, `<=`/`>=` and `IntervalDict` assignment succeed in spanwise, where portion also asks for `<=`/`>=` | `test_bounds_defining_only_lt_and_eq` |
| setting an unknown attribute | same on Python 3.13+; older interpreters word the message more briefly | |

## Subclass hooks

| Item | Status | Notes |
|---|---|---|
| results keep the class of `self` (left operand) | same | `test_plain_subclass_keeps_class_and_native_rules` |
| `from_atomic` override called where portion calls it | same | `test_intersection_calls_from_atomic_per_piece`, `test_complement_calls_from_atomic_per_gap`, `test_union_and_init_never_call_from_atomic` |
| `_mergeable` override called during normalisation and by `adjacent` | same | `test_adjacent_uses_mergeable` |
| hooks looked up on the class performing the operation | same | `test_hooks_of_the_class_performing_the_operation` |
| `AbstractDiscreteInterval` (`_step`, `_incr`, `_decr`) | same | golden `discrete`, upstream `test_discrete.py` |
| `overlaps` on a hooked class | differs: does not call `from_atomic` while answering | |

## `IntervalDict`

| Item | Status | Notes |
|---|---|---|
| one entry per distinct value, assignment, batch runs, value-object identity | same | `test_assignment_splits_and_merges`, `test_value_identity_rules` |
| `[]`, `get`, `in`, `find`, `domain`, `del`, `pop`, `popitem`, `setdefault`, `update`, `clear`, `copy`, `as_dict`, `|`, `|=`, `==`, `repr` | same | `test_lookup_get_and_restriction`, `test_deletion_pop_popitem_setdefault` |
| `combine` (`how`, `missing`, `pass_interval`, call order) | same | `test_combine_matches_readme` |
| `keys()`, `values()`, `items()` | same behaviour (live, `len`, `in`, iteration, integer indexing, slicing); differs in type: spanwise's own view classes rather than sortedcontainers' (no runtime dependency), and set operations on keys return a `set` | `test_views_are_live_and_indexable` |
| pickling | round trip, through a rebuild function | `test_or_eq_copy_pickle` |
| `_klass` and subclasses | same | `test_subclasses_and_klass` |
