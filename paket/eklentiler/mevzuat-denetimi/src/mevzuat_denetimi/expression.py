"""A limit that depends on the project (“3.00 + 0.50 * (kat_adedi - 4)”), worked out without running any code of the
one who wrote it: numbers, the project's own values, the four operations, comparisons, ``min``, ``max``, ``ceil``, and
``known(a, b)``: ``a``, or ``b`` where the project does not have it."""

from __future__ import annotations

import ast
import math
import operator
from collections.abc import Callable, Mapping, Sequence
from functools import lru_cache
from typing import Any


class Unknown(Exception):
    """The expression asks for a value the project does not have; its name is the argument."""


class Wrong(Exception):
    """The text is not an expression this reads."""


_BINARY = {ast.Add: operator.add, ast.Sub: operator.sub, ast.Mult: operator.mul, ast.Div: operator.truediv}
_COMPARE = {
    ast.Lt: operator.lt,
    ast.LtE: operator.le,
    ast.Gt: operator.gt,
    ast.GtE: operator.ge,
    ast.Eq: operator.eq,
    ast.NotEq: operator.ne,
}
_CALLS = {"min": min, "max": max, "ceil": math.ceil, "floor": math.floor, "round": round, "abs": abs, "sqrt": math.sqrt}


def work_out(text: str | float, names: Mapping[str, Any]) -> Any:
    """The expression's value with the project's values under their names."""
    if isinstance(text, int | float):
        return text
    try:
        return _value(_read(text), names, text)
    except (ZeroDivisionError, OverflowError, ValueError) as error:
        raise Wrong(text) from error


@lru_cache(maxsize=1024)
def _read(text: str) -> ast.expr:
    """The expression's tree: a rule is worked out for thing after thing, and tried on many a building."""
    if len(text) > 300:
        raise Wrong(text)
    try:
        return ast.parse(text.replace(",", ".") if "(" not in text else text, mode="eval").body
    except SyntaxError as error:
        raise Wrong(text) from error


def _value(node: ast.expr, names: Mapping[str, Any], text: str) -> Any:
    match node:
        case ast.Constant(value=bool() | int() | float() as value):
            return value
        case ast.Name(id=name):
            if names.get(name) is None:
                raise Unknown(name)
            return names[name]
        case ast.UnaryOp(op=ast.USub(), operand=inner):
            return -_value(inner, names, text)
        case ast.UnaryOp(op=ast.Not(), operand=inner):
            return not _value(inner, names, text)
        case ast.BinOp(left=a, op=op, right=b) if type(op) in _BINARY:
            return _BINARY[type(op)](_value(a, names, text), _value(b, names, text))
        case ast.BoolOp(op=op, values=values):
            every = isinstance(op, ast.And)
            result: Any = every
            for value in values:
                result = _value(value, names, text)
                if bool(result) is not every:
                    return result
            return result
        case ast.Compare(left=first, ops=ops, comparators=rest) if all(type(o) in _COMPARE for o in ops):
            left = _value(first, names, text)
            for op, node_ in zip(ops, rest, strict=True):
                right = _value(node_, names, text)
                if not _COMPARE[type(op)](left, right):
                    return False
                left = right
            return True
        case ast.IfExp(test=test, body=yes, orelse=no):
            return _value(yes if _value(test, names, text) else no, names, text)
        case ast.Call(func=ast.Name(id="known"), args=[*tries, last], keywords=[]):
            for attempt in tries:
                try:
                    return _value(attempt, names, text)
                except Unknown:
                    continue
            return _value(last, names, text)
        case ast.Call(func=ast.Name(id=name), args=args, keywords=[]) if name in _CALLS and args:
            return _CALLS[name](*(_value(a, names, text) for a in args))
    raise Wrong(text)


def names_read(text: str | float, names: Mapping[str, Any]) -> list[str]:
    """The names the value really came from: of ``known(a, b)`` the one that is known, of an if-else its own side."""
    if isinstance(text, int | float):
        return []

    def of(node: ast.expr) -> list[str]:
        match node:
            case ast.Name(id=name):
                return [name] if names.get(name) is not None else []
            case ast.IfExp(test=test, body=yes, orelse=no):
                return of(test) + of(yes if _value(test, names, text) else no)
            case ast.Call(func=ast.Name(id="known"), args=tries):
                return of(_known(tries, names, text))
        return [name for child in ast.iter_child_nodes(node) if isinstance(child, ast.expr) for name in of(child)]

    return list(dict.fromkeys(of(ast.parse(text, mode="eval").body)))


def _known(tries: Sequence[ast.expr], names: Mapping[str, Any], text: str) -> ast.expr:
    """Of ``known(a, b)`` the first the project has, else the last."""
    for attempt in tries[:-1]:
        try:
            _value(attempt, names, text)
        except Unknown:
            continue
        return attempt
    return tries[-1]


class _Rounded(Exception):
    """A step that is no sum: what it gave cannot be followed from the figures."""


def reckoned(text: str | float, names: Mapping[str, Any], told: Callable[[str, Any], str]) -> str:
    """The sum a limit came from, the project's values put in as ``told`` writes them: “3,00 + 0,50 × (6 − 4)”. Only what
    was taken stands in it: of ``known`` the value there is, of an if-else its side, of ``max`` the greatest, and nothing
    that adds nothing. Empty where the limit is no sum, hangs on nothing or was rounded."""
    if not names_in(text):
        return ""
    assert isinstance(text, str)

    def of(node: ast.expr) -> tuple[Any, str, int]:
        """A part's value, how it is written, and how closely that holds together: 1 a sum, 2 a product, 3 a value."""
        value = _value(node, names, text)
        match node:
            case ast.Constant():
                figure = f"{value:.2f}" if isinstance(value, float) and round(value, 2) == value else str(value)
                return value, figure.replace(".", ","), 3
            case ast.Name(id=name):
                return value, told(name, value), 3
            case ast.IfExp(test=test, body=yes, orelse=no):
                return of(yes if _value(test, names, text) else no)
            case ast.Call(func=ast.Name(id="known"), args=tries):
                return of(_known(tries, names, text))
            case ast.Call(func=ast.Name(id="min" | "max"), args=args):
                return of(next(a for a in args if _value(a, names, text) == value))
            case ast.BinOp(left=a, op=ast.Add() | ast.Sub() as op, right=b):
                (x, left, _), (y, right, close) = one, other = of(a), of(b)
                if not y:
                    return one
                if isinstance(op, ast.Add):
                    return (value, f"{left} + {right}", 1) if x else other
                return value, f"{left} − {right if close > 1 else f'({right})'}", 1
            case ast.BinOp(left=a, op=ast.Mult() | ast.Div() as op, right=b):
                (x, left, near), (y, right, close) = one, other = of(a), of(b)
                if not value:
                    return value, "0", 3
                if (y, close) == (1, 3):
                    return one
                if isinstance(op, ast.Mult) and (x, near) == (1, 3):
                    return other
                sign = "×" if isinstance(op, ast.Mult) else "÷"
                closest = 2 if isinstance(op, ast.Mult) else 3
                return value, f"{left if near > 1 else f'({left})'} {sign} {right if close >= closest else f'({right})'}", 2
        raise _Rounded

    try:
        _, words, close = of(_read(text))
    except _Rounded:
        return ""
    return words if close < 3 else ""


def names_in(text: str | float) -> set[str]:
    if isinstance(text, int | float):
        return set()
    try:
        return {n.id for n in ast.walk(ast.parse(text, mode="eval")) if isinstance(n, ast.Name)} - {*_CALLS, "known"}
    except SyntaxError:
        return set()
