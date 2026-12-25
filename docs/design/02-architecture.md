# 02 Architecture

Three layers, each with one job:

```
python/spanwise/          Python package: module layout, signatures, docstrings, IntervalDict,
                          string/data conversion, iterate, create_api, AbstractDiscreteInterval
crates/spanwise-py/       PyO3 extension `spanwise._spanwise`: the Interval class, bound keys,
                          comparison and hook adapters over Python objects
crates/spanwise-core/     no_std + alloc: atomics, normalisation, set algebra, comparisons,
                          the interval-to-slot index used by IntervalDict
```

## The core: generic over comparison and hooks

An interval is a sorted `Vec<Atomic<B, S>>` of non-empty, pairwise non-mergeable atomics, where
`Atomic { left: Side<S>, lower: B, upper: B, right: Side<S> }` and `Side<S>` is `Closed`, `Open`
or `Other(S)`: portion stores any object passed as a boundary, and its rules test `== CLOSED` and
`== OPEN` separately (docs/spec/01-api-interval.md, from_atomic step 3), so a third state is kept
rather than coerced.

Two traits carry everything the algorithms need from outside:

- `Order` compares bounds: `lt(a, b)` and `eq(a, b)`, both fallible (a Python comparison can raise),
  plus `is_pinf(b)` / `is_ninf(b)` and the infinity bound values. The algorithms only ever ask
  `<` and `==`, in the operand order the specification states, so a bound type that defines only
  `__lt__` and `__eq__` works wherever portion's does.
- `Hooks` creates and merges atomics: `from_atomic(left, lower, upper, right) -> Vec<Atomic>` and
  `mergeable(a, b) -> bool`. `PlainHooks` implements the base rules (spec 02-semantics.md §1-2);
  the extension supplies an adapter that calls a subclass's Python `from_atomic` / `_mergeable`.

Algorithms (each a module, each specified in docs/spec/02-semantics.md):

| Operation | Method | Cost |
|---|---|---|
| normalise (`Interval(*xs)`) | stable sort by `(lower, CLOSED before OPEN)`, then one sweep with `mergeable` | O(n log n) |
| union | merge of two sorted runs (left operand first on ties, which equals the stable sort of the concatenation), then the sweep | O(n + m) |
| intersection | two-pointer sweep over overlapping pairs; `from_atomic` per piece; normalised | O(n + m) |
| complement | one pass over the gaps; `from_atomic` per gap; normalised | O(n) |
| difference | `a & ~b`, as specified (bound identity and hook calls follow) | O(n + m) |
| value containment | binary search for the last atomic whose lower bound admits the value | O(log n) |
| interval containment, overlap, adjacency, `< <= > >=`, `==` | as specified, on enclosures where the spec says so | O(n + m) at most |

Bound objects are never copied or converted: results reuse the operands' objects, and which of
several equal objects survives follows the specification's tie rules.

## The extension: bound keys and a fast path

Each stored bound is `PyBound { obj: Py<PyAny>, key: Key }`, where `Key` is `Int(i64)`,
`Float(f64)`, `PInf`, `NInf` or `Obj`. The key is computed once when the bound enters an interval:
exact `int` (and `bool`) values that fit in 64 bits, exact `float`s, and the two infinity
singletons get native keys; every other object (Decimal, date, str, tuple, large ints, int
subclasses) is `Obj`. Comparisons between two native keys run in Rust (integer/float comparisons
are exact, as Python's are; NaN compares false); any comparison involving `Obj` calls Python's
rich comparison on the two original objects, in the specified operand order, so user types keep
their own semantics, including their own answers against the infinities.

`Interval` is a `#[pyclass(subclass)]` named `Interval` in module `spanwise.interval`. Every
operation runs with the hooks of the class performing it (`type(self)`, or the class called for
`Interval(*xs)`): for `Interval` itself, or a subclass whose MRO defines neither `from_atomic` nor
`_mergeable` below `Interval`, the core runs with `PlainHooks` and no Python call is made; when a
subclass overrides either, the adapter calls the override (with `Atomic` namedtuples for
`_mergeable`), and only for that hook. Results of a subclass are created through the subclass.

The infinities (`_PInf`, `_NInf`), `Bound` and the `Atomic` namedtuple are defined in the Python
package and registered with the extension once at import (`_spanwise._register(...)`); every entry
point fails with a clear error if registration did not happen, rather than assuming objects.

## The Python package

`spanwise` mirrors portion's module layout: `spanwise.const`, `.interval`, `.func`, `.io`,
`.dict`, `.api`, with the same public names and `__all__`. Pure-Python pieces are those dominated
by calls into user code or `re`, where a compiled version would gain little: `iterate`,
`to_string`/`from_string`, `to_data`/`from_data`, `create_api`, `AbstractDiscreteInterval`.

`IntervalDict` is a `MutableMapping` whose storage keeps one entry per distinct value (spec
03-intervaldict.md §1) plus two indexes: an interval-to-slot index in Rust (sorted disjoint
atomics, each tagged with the entry that owns it; point lookup and overlap search by binary
search), and a hash index from value to entry for values whose equality and hashing are those of
built-in types (int, float other than NaN, str, bytes, bool, None, and enum members using
`Enum`'s own `__eq__`/`__hash__`). Other values fall back to a scan in entry order, which is what
the specification describes, so the result is the same; only the work changes.
