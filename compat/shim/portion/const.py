"""Test-only shim: re-exports spanwise.const, including the infinity classes the suite imports."""

from spanwise.const import Bound, _NInf, _PInf, inf  # noqa: F401
