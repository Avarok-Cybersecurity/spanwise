# Security Policy

## Supported versions

| Version | Supported |
|---|---|
| default branch (`main`) | yes |
| latest 0.x minor | yes |
| anything else | no |

Security fixes ship in a patch release of the latest minor version.

## Reporting a vulnerability

Please report privately, not in a public issue: open a private security advisory at
<https://github.com/Avarok-Cybersecurity/spanwise/security/advisories/new>.

Include the spanwise version or commit, the Rust version, and a minimal program that shows
the problem. Expect an acknowledgement within a few days. Fixes are developed privately and
disclosed with the patched release, crediting the reporter unless you prefer otherwise.

## Threat model

spanwise stores and combines intervals whose bounds are Python objects supplied by the caller,
and parses interval strings with `from_string`. Its Rust core performs no I/O and forbids
`unsafe` code; the Python extension is a thin PyO3 layer.

**In scope:**

- memory unsafety of any kind, including in a dependency we rely on;
- a crash, abort or Python exception other than those portion 2.6.4 raises for the same
  input (docs/spec/);
- unbounded memory growth, a hang, or super-linear time in the number of atomic intervals for
  an operation that portion performs in linear time;
- `from_string` executing anything other than the converter the caller passed.

**Out of scope:**

- Exceptions raised by, or side effects of, the bound objects' own comparison methods or the
  callables the caller passes (`conv`, `replace`, `apply`, `combine`, `iterate` steps).
- Behaviour that matches portion 2.6.4 and is documented in `docs/COMPAT.md`.
