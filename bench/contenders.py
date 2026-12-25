"""The packages compared. Both expose the same interface, so a contender is a module plus the
version installed; bench/requirements.txt pins the versions."""

import importlib
from dataclasses import dataclass
from importlib.metadata import version
from typing import Any

NAMES = ("spanwise", "portion")


@dataclass(frozen=True)
class Contender:
    id: str
    version: str
    module: Any


def load(name: str) -> Contender:
    if name not in NAMES:
        raise SystemExit(f"unknown contender {name}")
    return Contender(name, version(name), importlib.import_module(name))
