"""Constants: the two boundary types and the two infinities."""

import enum

__all__ = ["Bound", "inf"]


class Bound(enum.Enum):
    """Bound types, either CLOSED for inclusive, or OPEN for exclusive."""

    CLOSED = True
    OPEN = False

    def __bool__(self):
        raise ValueError("The truth value of a bound is ambiguous.")

    def __invert__(self):
        return Bound.CLOSED if self is Bound.OPEN else Bound.OPEN

    def __str__(self):
        return self.name

    def __repr__(self):
        return self.name


class _Singleton:
    """Base of classes with exactly one instance: calling the class returns it."""

    __slots__ = ()

    def __new__(cls, *args, **kwargs):
        instance = cls.__dict__.get("_instance")
        if instance is None:
            instance = super().__new__(cls)
            setattr(cls, "_instance", instance)
        return instance

    def __reduce__(self):
        return (type(self), ())


class _PInf(_Singleton):
    """Represent positive infinity."""

    def __neg__(self):
        return _NInf()

    def __lt__(self, o):
        return False

    def __le__(self, o):
        return isinstance(o, _PInf)

    def __gt__(self, o):
        return not isinstance(o, _PInf)

    def __ge__(self, o):
        return True

    def __eq__(self, o):
        return isinstance(o, _PInf)

    def __hash__(self):
        return hash(float("+inf"))

    def __repr__(self):
        return "+inf"


class _NInf(_Singleton):
    """Represent negative infinity."""

    def __neg__(self):
        return _PInf()

    def __lt__(self, o):
        return not isinstance(o, _NInf)

    def __le__(self, o):
        return True

    def __gt__(self, o):
        return False

    def __ge__(self, o):
        return isinstance(o, _NInf)

    def __eq__(self, o):
        return isinstance(o, _NInf)

    def __hash__(self):
        return hash(float("-inf"))

    def __repr__(self):
        return "-inf"


inf = _PInf()
