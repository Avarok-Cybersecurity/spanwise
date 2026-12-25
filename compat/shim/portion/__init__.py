"""Test-only shim: a `portion` package that re-exports spanwise, so portion's own test suite can
run unmodified against spanwise (compat/run-upstream-suite.sh). It is not shipped in the wheel."""

from spanwise import *  # noqa: F401,F403
from spanwise import Bound, __all__, __version__  # noqa: F401

from . import api, const, dict, func, interval, io  # noqa: F401,E402
