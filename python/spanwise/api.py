"""Experimental: build an API module bound to an Interval subclass."""

import importlib.machinery
import types
from functools import partial

from .const import Bound, inf
from .dict import IntervalDict
from .func import closed, closedopen, empty, iterate, open, openclosed, singleton
from .io import from_data, from_string, to_data, to_string

__all__ = ["create_api"]


def create_api(interval, *, interval_dict=None, name=None):
    """
    Create a spanwise-compatible API for given Interval subclass (experimental).

    :param interval: a subclass of Interval.
    :param interval_dict: a subclass of IntervalDict (default: a new one named <Name>Dict).
    :param name: name of the new module (default: 'portion_' + interval.__name__).
    :return: a module object.
    """
    module_name = "portion_" + interval.__name__ if name is None else name
    module = types.ModuleType(module_name)
    module.__doc__ = None
    module.__spec__ = importlib.machinery.ModuleSpec(module_name, None)
    module.__loader__ = None
    module.__package__ = ""
    if interval_dict is None:
        interval_dict = type(
            interval.__name__ + "Dict",
            (IntervalDict,),
            {"_klass": interval, "__module__": "abc"},
        )
    module.Interval = interval
    module.IntervalDict = interval_dict
    module.inf = inf
    module.CLOSED = Bound.CLOSED
    module.OPEN = Bound.OPEN
    for function in (closed, open, openclosed, closedopen, singleton, empty, from_string,
                     from_data):
        setattr(module, function.__name__, partial(function, klass=interval))
    module.iterate = iterate
    module.to_string = to_string
    module.to_data = to_data
    return module
