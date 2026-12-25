"""spanwise: data structure and operations for intervals, computed by a Rust core.

A drop-in replacement for the interface of portion 2.6.4.
"""

from .api import create_api
from .const import Bound, inf
from .dict import IntervalDict
from .func import closed, closedopen, empty, iterate, open, openclosed, singleton
from .interval import AbstractDiscreteInterval, Interval
from .io import from_data, from_string, to_data, to_string

CLOSED = Bound.CLOSED
OPEN = Bound.OPEN

__all__ = [
    "CLOSED",
    "OPEN",
    "AbstractDiscreteInterval",
    "Interval",
    "IntervalDict",
    "closed",
    "closedopen",
    "create_api",
    "empty",
    "from_data",
    "from_string",
    "inf",
    "iterate",
    "open",
    "openclosed",
    "singleton",
    "to_data",
    "to_string",
]

__version__ = "0.1.0"
