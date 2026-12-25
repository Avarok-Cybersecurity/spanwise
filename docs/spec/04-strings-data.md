# 04 — Strings and data: `to_string`, `from_string`, `to_data`, `from_data`

Signatures: 01d-api-io-ext.md. All four are in `portion.io` and re-exported.

## 1. `to_string(interval, conv=repr, *, disj, sep, left_open, left_closed, right_open, right_closed, pinf, ninf)`

1. Empty interval → `left_open + right_open` (default `'()'`; `disj` is not touched, so
   `disj=None` works here).
2. Otherwise, for each atomic in order build a string by **left-to-right `+`
   concatenation**: `left_closed`/`left_open` (by `left == CLOSED`), then the lower text,
   then — unless the atomic is a singleton (`lower == upper`) — `sep` and the upper text,
   then `right_closed`/`right_open`. Bound text: `ninf` if the bound equals `-inf`,
   `pinf` if it equals `+inf`, else `conv(bound)`. `conv` is called for lower then upper
   of every atomic, **twice for a singleton** (its result printed once), never for
   portion infinities.
3. Join the atomic strings with `disj.join(...)` (so `disj` must be a `str`:
   `disj=None` on a non-empty interval → `AttributeError: 'NoneType' object has no
   attribute 'join'`; `disj=b' | '` → `TypeError: sequence item 0: expected a bytes-like
   object, str found`).

Non-`str` pieces fail inside the concatenation: `conv` returning an int →
`TypeError: can only concatenate str (not "int") to str`; `sep=5` → same message;
`left_closed=5` → `TypeError: unsupported operand type(s) for +: 'int' and 'str'`;
`to_string(5)` → `AttributeError: 'int' object has no attribute 'empty'`;
`conv=None` → `TypeError: 'NoneType' object is not callable`.

Examples: `P.to_string(P.closedopen(0, 1))` → `'[0,1)'`; `P.to_string(P.closed('a','b'))` →
`"['a','b']"`, with `conv=str` → `'[a,b]'`; `P.to_string(P.closed(0,1) | P.singleton(3))` →
`'[0,1] | [3]'`; `P.to_string(P.empty(), left_open='<', right_open='>')` → `'<>'`;
`P.to_string(P.singleton(1), sep=' - ', left_closed='<', right_closed='>')` → `'<1>'`;
`P.to_string(P.closed(-P.inf, P.inf), pinf='oo', ninf='-oo')` → `'(-oo,oo)'`; float
infinities go through `conv`: `P.to_string(P.closed(0, float('inf')))` → `'[0,inf]'`.
README example: `x = P.openclosed(0, 1) | P.closed(2, P.inf)` with `disj=' or ', sep=' - ',
left_closed='<', right_closed='>', left_open='..', right_open='..', pinf='+oo',
ninf='-oo', conv=lambda v: '"{}"'.format(v)` → `'.."0" - "1"> or <"2" - +oo..'`.
`repr(interval)` equals `to_string(interval)` with defaults.

## 2. `from_string(string, conv, *, bound, disj, sep, left_open, left_closed, right_open, right_closed, pinf, ninf, klass)`

All keyword parameters except `klass` are **regular-expression sources** (Python `re`
syntax). Each is used as a self-contained group, so alternations inside them do not leak
(`bound='(a)|(b)'`, `sep='(,)'`, named groups in `left_closed` all work).

**Atomic grammar** (one atomic interval, matched at the current position, not anchored at
the end):

```
ATOMIC := LEFT ( LOWER SEP UPPER | SINGLE )? RIGHT
LEFT   := left_open | left_closed         (tried in this order)
RIGHT  := right_open | right_closed
LOWER, UPPER, SINGLE := bound             (default '.+?', i.e. lazy, at least one char)
```

The pair form is tried before the singleton form; with the lazy default the lower bound
is the shortest prefix after which `SEP UPPER RIGHT` can match, and the upper bound the
shortest text followed by a right boundary.

**String grammar**: parse one `ATOMIC` at position 0; while the position is not at the end
of the string, match `disj` at the current position, then another `ATOMIC`. Any failure
→ `ValueError: "<string>" cannot be parsed to an interval.` (the original string between
double quotes, unescaped, newlines included). There is **no backtracking across atomics**
and no implicit whitespace: leading/trailing spaces, a trailing or leading `disj`, two
atomics without `disj`, or text the next step cannot consume all fail. A `disj` pattern is
only compiled when a second atomic is reached (`disj='('` passes with one atomic, raises
`re.PatternError`/`re.error` with two); invalid boundary patterns raise the `re` error
immediately (`left_closed='('` → `PatternError: missing ), unterminated subpattern at
position 0` on Python 3.13). `string` must be `str` (`bytes` → `TypeError: cannot use a
string pattern on a bytes-like object`; `5` → `TypeError: expected string or bytes-like
object, got 'int'`).

**Conversion of each matched atomic**, in input order:

- boundaries: `OPEN` if the left text matched `left_open` (first alternative), `CLOSED`
  if it matched `left_closed`; likewise on the right;
- each bound text `s` (lower then upper; a singleton's text once): if
  `re.fullmatch(pinf, s)` → `P.inf`; elif `re.fullmatch(ninf, s)` → `-P.inf`; else
  `conv(s)` (exceptions from `conv` propagate unchanged, e.g. `ValueError: invalid literal
  for int() with base 10: 'x'`). Note `pinf` is tested first, and both are tested in both
  positions (`'[0,1]'` with `pinf='1', ninf='1'` → `[0,+inf)`; `'[1,2]'` → `()`);
- a singleton form uses the converted value for both bounds;
- no bound (`[]`, `()`, `[)`, …) → the empty interval;
- the atomic is `klass.from_atomic(left, lower, upper, right)`.

The result is `klass(*atomics)` (normalised; order in the string is irrelevant). Even
`'()'` goes through `klass` (`klass=None` → `AttributeError: 'NoneType' object has no
attribute 'from_atomic'`).

**Observed consequences with the defaults** (`bound='.+?'`, `disj=' ?\| ?'`, `sep=', ?'`):
`'[0,1]'`, `'[0, 1]'` → `[0,1]`; `'[0,  1]'` with `int` → `[0,1]` (`int` strips the
leading space of `' 1'`) but with an identity `conv` → `()` (`' 2'` sorts before `'1'`);
`'[0 ,1]'` → `[0,1]` (`int('0 ')`); `'[1]'` → `[1]`; `'(1)'`, `'[1)'`, `'[]'`, `'()'` →
`()`; `'[0,1] | [2,3]'`, `'[0,1]|[2,3]'`, `'[0,1] |[2,3]'`, `'[0,1]| [2,3]'` all parse;
`'[0,1]  |  [2,3]'` fails; `'[2,3] | [0,1]'` → `[0,1] | [2,3]`; `'[0,2] | [1,3]'` → `[0,3]`;
`'[0,1] | ()'` → `[0,1]`; `'(-inf,+inf)'`, `'[-inf,+inf]'` → `(-inf,+inf)`;
`'(+inf,-inf)'` → `()`; `'[+inf]'` → `()`; `'[1,+inf]'` → `[1,+inf)`; `'(inf,1]'` with
`int` → `ValueError: invalid literal for int() with base 10: 'inf'` (only `+inf` is
infinity); `'(1,inf]'` with `float` → `(1.0,inf]`; `'[-inf2,1]'` → the text `-inf2` goes to
`conv` (full-match rule, 2.6.3); `'[0,1,2]'` with `str` → `['0','1,2']`; `'[a|b]'` →
`['a|b']`; `'[,]'` → `[',']`; `'[a,]'` → `['a,']`; `'[a, ]'` → `()` (upper `' '`);
`'[ a , b ]'` → `[' a ','b ']`; `'[a,b]] | [c,d]'` fails; `'[0,1'`, `'0,1'`, `''`,
`' [0,1]'`, `'[0,1] '`, `'[0,1]\n'`, `'[0,1]|'`, `'|[0,1]'`, `'[0,1][2,3]'` fail.
`bound=None` is interpolated as the literal pattern `None` (`'[None,None]'` with
`bound=None` → `['None']`; `'[0,1]'` → parse error).

Custom patterns: `'<1 - 2>'` with `sep=' - ', left_closed='<', right_closed='>'` →
`[1,2]`; README: `'[(0, 1), (2, 3)]'` with `conv=eval, bound=r'\(.+?\)'` →
`[(0, 1),(2, 3)]`; `bound=r'\d'` on `'[10,1]'` fails; `disj=''` parses `'[a,b][c,d]'`.
Edge: a `left_open`/`left_closed` that matches the empty string is accepted (`left_open`
wins: `'[a,b]'` with `left_open=''` → `('[a','b']`), but a `right_open`/`right_closed`
pattern that can match the empty string makes **every** input fail to parse.

## 3. Round trips

For intervals whose bounds' `repr` can be parsed back by `conv` and contains no text the
default patterns would split (`,`, `|`, brackets), `from_string(to_string(i), conv) == i`
(golden category `roundtrip`: ints, floats, and strings with `conv=lambda s: s[1:-1]`).
With custom parameters both sides must agree (note `to_string` takes literals while
`from_string` takes regexes: `'+oo'` must be passed as `r'\+oo'`).

## 4. `to_data(interval, conv=None, *, pinf=float('inf'), ninf=float('-inf'))`

Returns a `list` of 4-tuples, one per atomic: `(left.value, lower', upper', right.value)`
— i.e. `True` for `CLOSED`, `False` for `OPEN` (the boundary's `.value`; a non-`Bound`
boundary raises `AttributeError: 'bool' object has no attribute 'value'`). `lower'` is
`ninf` if `lower == -inf`, else `conv(lower)`; `upper'` is `pinf` if `upper == inf`, else
`conv(upper)`; `conv=None` is the identity; `conv` is called for every finite bound,
singletons twice. Empty interval → `[]`. `to_data(5)` → `TypeError: 'int' object is not
iterable`. Examples: `P.to_data(P.openclosed(0, 2))` → `[(False, 0, 2, True)]`;
`P.to_data(P.open(-P.inf, P.inf))` → `[(False, -inf, inf, False)]` (floats);
`P.to_data(P.closed(-P.inf, 1), ninf=None)` → `[(False, None, 1, True)]`;
`conv=str` does not touch infinities: `[(False, -inf, '1', True)]`.

## 5. `from_data(data, conv=None, *, pinf=float('inf'), ninf=float('-inf'), klass=Interval)`

`data` is any iterable of 4-item iterables (lists, tuples, an iterator). For each item:
unpack `left, lower, upper, right` (`ValueError: not enough values to unpack (expected 4,
got 3)` / `too many values to unpack (expected 4)`; a non-iterable item → `TypeError:
cannot unpack non-iterable int object`; `from_data(5)` → `TypeError: 'int' object is not
iterable`); boundaries via `Bound(left)`, `Bound(right)` (so `True`/`1` → `CLOSED`,
`False`/`0` → `OPEN`, a `Bound` passes through, others → `ValueError: 'x' is not a valid
Bound`, `ValueError: None is not a valid Bound`); each bound value `x`: `P.inf` if
`x == pinf`, elif `-P.inf` if `x == ninf`, else `conv(x)` (identity by default) — `pinf`
first, both checked in both positions (`[(True, 5, 7, True)]` with `pinf=5, ninf=5` →
`()`). Atomics: `klass.from_atomic(...)`; result `klass(*atomics)`. Examples:
`P.from_data([(True, float('-inf'), float('inf'), True)])` → `(-inf,+inf)`;
`P.from_data([(True, 0, 2, True), (True, 1, 3, False)])` → `[0,3)`;
`P.from_data([(True, (2011, 3, 15), (2013, 10, 10), False)], conv=lambda v:
datetime.date(*v))` → `[datetime.date(2011, 3, 15),datetime.date(2013, 10, 10))`;
`P.from_data([(True, float('-inf'), 1, True)], ninf=None)` → `[-inf,1]` (a float bound).
`P.to_data(P.from_data(d)) == d` for well-formed `d` with default infinities.
