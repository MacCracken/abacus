"""The truth that abacus is held to: exact mathematics, and never an implementation's output.

    python3 -I -B scripts/oracle/truth.py [--count N] [--seed S] [--jobs J] [--run CMD] [--refused] | --write N

Writes random expressions and conversions, computes what each is worth by itself, and compares build/answers
(programs/answers.cyr) with that, bit for bit: the one error limit is half a unit in the last place (docs/adr/001).

- An expression is made as a tree. Its value is a Python Fraction for as long as it is rational, and an MPFR number of
  6,000 bits after that. Its text is written from the same tree with the grammar's own precedence.
- Two numbers that agree to 5,900 bits are taken for equal: sqrt(2)^2 is 2. A tree with a number between that and
  what can be told is left out.
- A conversion is one rational or a rational times pi, from the primary definitions below, which are not those of
  src/units.cyr but what those follow from.

Needs the standard library and libmpfr, by ctypes. Nothing of abaco, Cyrius or Rust is read.
"""
import argparse
import ctypes
import ctypes.util
import math
import multiprocessing
import random
import struct
import subprocess
import sys
from fractions import Fraction as Q

PREC = 6000
ZERO = -5900                      # two numbers of size 1 that differ by less than 2^ZERO are equal,
GREY = -3000                      # and nothing is said of two that differ by less than this

_m = ctypes.CDLL(ctypes.util.find_library("mpfr") or "libmpfr.so.6")
_T = ctypes.c_byte * 32
_P = ctypes.c_void_p
_L = ctypes.c_long
_I = ctypes.c_int
_m.mpfr_init2.argtypes = [_P, _L]
_m.mpfr_init2.restype = None
_m.mpfr_clear.argtypes = [_P]
_m.mpfr_clear.restype = None
_m.mpfr_set_str.argtypes = [_P, ctypes.c_char_p, _I, _I]
_m.mpfr_get_d.argtypes = [_P, _I]
_m.mpfr_get_d.restype = ctypes.c_double
_m.mpfr_get_exp.argtypes = [_P]
_m.mpfr_get_exp.restype = _L
_m.mpfr_sgn.argtypes = [_P]
_m.mpfr_number_p.argtypes = [_P]
_m.mpfr_get_str.argtypes = [_P, _P, _I, ctypes.c_size_t, _P, _I]
_m.mpfr_get_str.restype = _P
_m.mpfr_free_str.argtypes = [_P]
_m.mpfr_free_str.restype = None
ONE = ("sqrt", "exp", "log", "log2", "log10", "sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh",
       "asinh", "acosh", "atanh", "gamma", "abs", "neg")
TWO = ("add", "sub", "mul", "div", "pow", "atan2")
for _n in ONE:
    getattr(_m, "mpfr_" + _n).argtypes = [_P, _P, _I]
for _n in TWO:
    getattr(_m, "mpfr_" + _n).argtypes = [_P, _P, _P, _I]
_m.mpfr_const_pi.argtypes = [_P, _I]


class Undefined(Exception):
    """There is no such real number."""


class Overflow(Exception):
    """The value is past every binary64."""


class Skip(Exception):
    """Nothing is said about this one."""


class M:
    """An MPFR number of PREC bits, rounded to nearest."""

    def __init__(self):
        self.t = _T()
        self.p = ctypes.addressof(self.t)
        _m.mpfr_init2(self.p, PREC)

    def __del__(self):
        _m.mpfr_clear(self.p)

    def sign(self):
        return _m.mpfr_sgn(self.p)

    def exp(self):
        return _m.mpfr_get_exp(self.p)


def m(x):
    """x, a Fraction or an M, as an M."""
    if isinstance(x, M):
        return x
    a, b, r = M(), M(), M()
    _m.mpfr_set_str(a.p, b"%x" % x.numerator, 16, 0)
    _m.mpfr_set_str(b.p, b"%x" % x.denominator, 16, 0)
    _m.mpfr_div(r.p, a.p, b.p, 0)
    return r


def call(name, *xs):
    r = M()
    xs = [m(x) for x in xs]
    getattr(_m, "mpfr_" + name)(r.p, *[x.p for x in xs], 0)
    if not _m.mpfr_number_p(r.p):
        raise Skip                                    # every domain is looked at before the call
    if r.sign() == 0:
        if name in ("mul", "div", "pow", "exp"):
            raise Skip                                # below MPFR's range, and not 0
        return Q(0)
    if r.exp() > 5000:
        raise Skip
    return r


def pi():
    r = M()
    _m.mpfr_const_pi(r.p, 0)
    return r


def settled(x, scale=0):
    """x, or 0 for one that is none: what is left when equal numbers of about 2^scale cancel."""
    if isinstance(x, Q) or x.sign() == 0:
        return x
    if x.exp() < ZERO + scale:
        return Q(0)
    if x.exp() < GREY + scale:
        raise Skip
    return x


def size(x):
    if isinstance(x, Q):
        return 0 if x == 0 else x.numerator.bit_length() - x.denominator.bit_length()
    return x.exp()


def sign(x):
    if isinstance(x, Q):
        return (x > 0) - (x < 0)
    return x.sign()


def add(a, b, name="add"):
    if isinstance(a, Q) and isinstance(b, Q):
        return a + b if name == "add" else a - b
    if sign(b) == 0:
        return a
    if sign(a) == 0:
        return b if name == "add" else mul(b, Q(-1))
    return settled(call(name, a, b), max(size(a), size(b)))


def sub(a, b):
    return add(a, b, "sub")


def mul(a, b):
    if isinstance(a, Q) and isinstance(b, Q):
        return a * b
    if sign(a) == 0 or sign(b) == 0:
        return Q(0)
    return call("mul", a, b)


def div(a, b):
    if sign(b) == 0:
        raise Undefined
    if isinstance(a, Q) and isinstance(b, Q):
        return a / b
    if sign(a) == 0:
        return Q(0)
    return call("div", a, b)


def cmp(a, b):
    return sign(sub(a, b))


def nearest_integer(x):
    """The integer that x is, or None; and its floor."""
    if isinstance(x, Q):
        return (x.numerator if x.denominator == 1 else None), math.floor(x)
    if x.exp() > 2000 or x.exp() < -900:
        raise Skip
    e = _L()
    s = _m.mpfr_get_str(None, ctypes.byref(e), 16, 0, x.p, 0)
    text = ctypes.string_at(s).decode()
    _m.mpfr_free_str(s)
    neg = text.startswith("-")
    digits = text.lstrip("-")
    q = Q(int(digits, 16)) * Q(16) ** (e.value - len(digits))
    if neg:
        q = -q
    near = round(q)
    gap = abs(q - near)
    if gap < Q(1, 2 ** 3900):
        return near, near
    if gap < Q(1, 2 ** 1000):
        raise Skip
    return None, math.floor(q)


def whole(x):
    n, _ = nearest_integer(x)
    if n is None:
        raise Undefined
    return n


def floor(x):
    return Q(nearest_integer(x)[1])


def power(a, b):
    if sign(b) == 0:
        return Q(1)                                   # 0^0 too: Knuth, Two notes on notation, 1992
    if sign(a) == 0:
        if sign(b) < 0:
            raise Undefined
        return Q(0)
    n = nearest_integer(b)[0] if size(b) < 60 else None
    if n is None and isinstance(b, Q) and b.denominator == 1:
        raise Skip
    if n is not None and isinstance(a, Q) and abs(n) * max(1, max(a.numerator.bit_length(), a.denominator.bit_length())) < 20000:
        return a ** n
    if n is not None:
        b = Q(n)
    if sign(a) < 0 and n is None:
        raise Undefined
    if abs(size(b)) > 40 or abs(size(a)) > 4000:
        raise Skip
    r = call("pow", a, b)
    if n is None and isinstance(a, Q) and isinstance(b, Q):
        # A root may be rational: (1/4)^(1/2).
        k = b.denominator
        if k < 64:
            u, v = iroot(a.numerator, k), iroot(a.denominator, k)
            if u ** k == a.numerator and v ** k == a.denominator:
                return power(Q(u, v), Q(b.numerator))
    return r


def iroot(n, k):
    if n < 2:
        return n
    x = 1 << -(-n.bit_length() // k)
    while True:
        y = ((k - 1) * x + n // x ** (k - 1)) // k
        if y >= x:
            return x
        x = y


def is_prime(n):
    if n < 2:
        return False
    for p in (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37):
        if n % p == 0:
            return n == p
    d, s = n - 1, 0
    while d % 2 == 0:
        d, s = d // 2, s + 1
    for a in (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37):
        x = pow(a, d, n)
        if x in (1, n - 1):
            continue
        for _ in range(s - 1):
            x = x * x % n
            if x == n - 1:
                break
        else:
            return False
    return True


def totient(n):
    r, p = n, 2
    while p * p <= n:
        if n % p == 0:
            while n % p == 0:
                n //= p
            r -= r // p
        p += 1
    return r - r // n if n > 1 else r


def natural(x):
    n = whole(x)
    if n < 0 or n >= 2 ** 63:
        raise Undefined
    return n


def function(name, args):
    a = args[0]
    if name in ("sin", "cos", "atan", "exp", "sinh", "cosh", "tanh", "asinh"):
        if sign(a) == 0:
            return Q(1) if name in ("cos", "exp", "cosh") else Q(0)
        if name in ("exp", "sinh", "cosh") and size(a) > 11:
            raise Skip
        r = call(name, a)
        return settled(r) if name in ("sin", "cos") else r
    if name == "tan":
        c = function("cos", [a])
        if sign(c) == 0:
            raise Undefined
        return div(function("sin", [a]), c)
    if name == "sqrt":
        if sign(a) < 0:
            raise Undefined
        return power(a, Q(1, 2)) if isinstance(a, Q) else call("sqrt", a)
    if name in ("ln", "log", "log10", "log2"):
        if sign(a) <= 0:
            raise Undefined
        if cmp(a, Q(1)) == 0:
            return Q(0)
        if isinstance(a, Q) and name != "ln":
            base = 2 if name == "log2" else 10
            for k in range(-400, 401):
                if a == Q(base) ** k:
                    return Q(k)
        return call({"ln": "log", "log": "log10"}.get(name, name), a)
    if name in ("asin", "acos", "atanh"):
        side = cmp(function("abs", [a]), Q(1))
        if side > 0 or (side == 0 and name == "atanh"):
            raise Undefined
        if side == 0:
            half = div(pi(), Q(2))
            if name == "asin":
                return half if sign(a) > 0 else mul(half, Q(-1))
            return Q(0) if sign(a) > 0 else pi()
        if sign(a) == 0:
            return div(pi(), Q(2)) if name == "acos" else Q(0)
        return call(name, a)
    if name == "acosh":
        side = cmp(a, Q(1))
        if side < 0:
            raise Undefined
        return Q(0) if side == 0 else call(name, a)
    if name == "abs":
        return a if sign(a) >= 0 else mul(a, Q(-1))
    if name == "floor":
        return floor(a)
    if name == "ceil":
        return -floor(mul(a, Q(-1)))
    if name == "round":                               # a half goes away from zero
        r = floor(add(function("abs", [a]), Q(1, 2)))
        return r if sign(a) >= 0 else -r
    if name == "trunc":
        r = floor(function("abs", [a]))
        return r if sign(a) >= 0 else -r
    if name == "fract":                               # Graham, Knuth, Patashnik, Concrete Mathematics, 3.1
        return sub(a, floor(a))
    if name in ("sign", "sgn"):
        return Q(sign(a))
    if name == "deg":
        return div(mul(a, Q(180)), pi()) if sign(a) else Q(0)
    if name == "rad":
        return div(mul(a, pi()), Q(180)) if sign(a) else Q(0)
    if name == "factorial":
        n = nearest_integer(a)[0]
        if n is not None:
            if n < 0:
                raise Undefined
            if n > 2000:
                raise Skip
            return Q(math.factorial(n))
        if size(a) > 9:
            raise Skip
        return call("gamma", add(a, Q(1)))
    if name in ("fib", "fibonacci"):
        x, y = 0, 1
        n = natural(a)
        if n > 5000:
            raise Skip
        for _ in range(n):
            x, y = y, x + y
        return Q(x)
    if name == "isprime":
        n = nearest_integer(a)[0]
        return Q(int(n is not None and is_prime(n)))
    if name == "nextprime":
        n = natural(a) + 1
        while not is_prime(n):
            n += 1
        return Q(n)
    if name == "prevprime":
        n = natural(a) - 1
        while n > 1 and not is_prime(n):
            n -= 1
        if n < 2:
            raise Undefined
        return Q(n)
    if name == "totient":
        n = natural(a)
        if n > 10 ** 10:
            raise Skip
        return Q(totient(n)) if n else Q(0)
    if name in ("mean", "avg"):
        return div(total(args), Q(len(args)))
    if name == "median":
        xs = ordered(args)
        k = len(xs)
        return div(add(xs[(k - 1) // 2], xs[k // 2]), Q(2))
    if name in ("stddev", "stdev"):
        mean = div(total(args), Q(len(args)))
        ds = [sub(x, mean) for x in args]
        return function("sqrt", [div(total([mul(d, d) for d in ds]), Q(len(args)))])
    b = args[1]
    if name == "min":
        return a if cmp(a, b) <= 0 else b
    if name == "max":
        return a if cmp(a, b) >= 0 else b
    if name == "pow":
        return power(a, b)
    if name == "atan2":
        if sign(a) == 0:
            return pi() if sign(b) < 0 else Q(0)
        if sign(b) == 0:
            return mul(div(pi(), Q(2)), Q(sign(a)))
        return call("atan2", a, b)
    if name in ("gcd", "lcm"):
        x, y = natural(function("abs", [a])), natural(function("abs", [b]))
        return Q(math.gcd(x, y) if name == "gcd" else math.lcm(x, y))
    if name in ("binomial", "choose"):
        n, k = natural(a), natural(b)
        if min(k, n - k) > 2000:
            raise Skip
        return Q(math.comb(n, k))
    raise KeyError(name)


def total(xs):
    s = Q(0)
    for x in xs:
        s = add(s, x)
    return s


def ordered(xs):
    out = []
    for x in xs:
        i = len(out)
        while i > 0 and cmp(out[i - 1], x) > 0:
            i -= 1
        out.insert(i, x)
    return out


def to_f64(x):
    """The binary64 nearest to x, ties to even."""
    if isinstance(x, Q):
        try:
            return x.numerator / x.denominator          # correctly rounded for integers of any size
        except OverflowError:
            raise Overflow from None
    d = _m.mpfr_get_d(x.p, 0)
    if math.isinf(d):
        raise Overflow
    if d != 0:
        # 6,000 bits do not tell a number a hair beside a tie from the tie, which goes to even.
        half = Q(math.ulp(d)) / 2
        for side in (Q(d) - half, Q(d) + half):
            gap = sub(x, side)
            if sign(gap) == 0:
                raise Skip
    return d


def show(d):
    """The display text of a binary64, by the rule of src/number.cyr."""
    if d == int(d) and abs(d) < 2 ** 53:
        return str(int(d))
    mant, e = ("%.14e" % d).split("e")
    if math.isinf(float("%.14e" % d)):
        mant, e = (repr(d) + "e0").split("e")[:2]
    neg, digits, e = mant.startswith("-"), mant.lstrip("-").replace(".", "").rstrip("0") or "0", int(e)
    if e >= 15 or e < -6:
        text = digits[0] + ("." + digits[1:] if digits[1:] else "") + "e" + str(e)
    elif e < 0:
        text = "0." + "0" * (-e - 1) + digits
    else:
        whole_part = digits[:e + 1].ljust(e + 1, "0")
        text = whole_part + ("." + digits[e + 1:] if digits[e + 1:] else "")
    return ("-" if neg else "") + text


# ---- random expressions, each with its text and how tightly the outermost operator binds ----

SUM, PRODUCT, SIGNED, POWER, POSTFIX, PRIMARY = range(6)
REAL = ["sqrt", "abs", "exp", "ln", "log", "log10", "log2", "sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh",
        "tanh", "asinh", "acosh", "atanh", "floor", "ceil", "round", "trunc", "fract", "sign", "sgn", "deg", "rad"]
WHOLE = ["fib", "fibonacci", "isprime", "nextprime", "prevprime", "totient", "factorial"]
PAIR = ["min", "max", "pow", "atan2"]
WHOLE_PAIR = ["gcd", "lcm", "binomial", "choose"]
MANY = ["mean", "avg", "median", "stddev", "stdev"]


class Tree:
    def __init__(self, text, level, value):
        self.text, self.level, self.value = text, level, value

    def at(self, level):
        return self.text if self.level >= level else "(" + self.text + ")"


def value_of(f):
    """f(), or the exception that says why there is no value: errors go up through a tree as values do."""
    try:
        return f()
    except (Undefined, Overflow, Skip) as e:
        return e


def join(f, *trees):
    for t in trees:
        if isinstance(t.value, Exception):
            return t.value
    return value_of(lambda: f(*[t.value for t in trees]))


def number(r):
    kind = r.randrange(9)
    if kind < 3:
        text = str(r.randrange(0, 21))
    elif kind == 3:
        text = r.choice(["0.1", "0.2", "0.3", ".5", "1.5", "2.25", "1e1", "1e-3", "2.5E+2", "100", "1000", "0.7", "1e16"])
    elif kind == 4:
        text = "%d.%0*d" % (r.randrange(100), r.randrange(1, 6), r.randrange(10))
    elif kind == 5:
        text = str(r.randrange(10 ** r.randrange(1, 18)))
    elif kind == 6:
        text = "%.*e" % (r.randrange(17), r.uniform(1, 10) * 10.0 ** r.randrange(-30, 30))
    else:
        name, value = r.choice([("x", Q(5, 2)), ("n", Q(3)), ("pi", None), ("Pi", None), ("e", 1), ("tau", 2)])
        if value is None:
            return Tree(name, PRIMARY, pi())
        if name == "e":
            return Tree(name, PRIMARY, call("exp", Q(1)))
        if name == "tau":
            return Tree(name, PRIMARY, mul(pi(), Q(2)))
        return Tree(name, PRIMARY, value)
    return Tree(text, PRIMARY, Q(text.lower() if not text.startswith(".") else "0" + text))


def small_whole(r):
    n = r.choice([r.randrange(12), r.randrange(100), r.randrange(180), r.randrange(10 ** 6), r.randrange(2 ** 40), r.randrange(2 ** 62)])
    return Tree(str(n), PRIMARY, Q(n))


def tree(r, depth):
    kind = r.randrange(20) if depth else 0
    gap = r.choice(["", " "])

    def under():
        return tree(r, depth - 1)

    if kind < 3:
        return number(r)
    if kind < 6:
        a, b = under(), under()
        plus = r.randrange(2)
        return Tree(a.at(SUM) + gap + "-+"[plus] + gap + b.at(PRODUCT), SUM, join(add if plus else sub, a, b))
    if kind < 8:
        a, b = under(), under()
        return Tree(a.at(PRODUCT) + gap + "*" + gap + b.at(SIGNED), PRODUCT, join(mul, a, b))
    if kind == 8:
        # Without a sign: a number or a parenthesis before a name or a parenthesis
        a, b = Tree(str(r.randrange(1, 30)), PRIMARY, None), under()
        a.value = Q(a.text)
        text = b.text if b.level == PRIMARY and (b.text[0].isalpha() or b.text[0] == "(") else "(" + b.text + ")"
        if text[0] in "eE":
            gap = " "                                 # 25e-2 is a quarter, and not 25 e - 2
        return Tree(a.text + gap + text, PRODUCT, join(mul, a, b))
    if kind == 9:
        a, b = under(), under()
        return Tree(a.at(PRODUCT) + gap + "/" + gap + b.at(SIGNED), PRODUCT, join(div, a, b))
    if kind == 10:
        a, b = under(), r.choice([number(r), under()])
        return Tree(a.at(POSTFIX) + gap + r.choice(["^", "**"]) + gap + b.at(SIGNED), POWER, join(power, a, b))
    if kind == 11:
        a = under()
        return Tree("-" + a.at(SIGNED), SIGNED, join(lambda x: mul(x, Q(-1)), a))
    if kind == 12:
        a, b = under(), under()
        right = "(" + b.text + ")" if b.text[0] in "+-" else b.at(SIGNED)
        return Tree(a.at(PRODUCT) + gap + "%" + gap + right, PRODUCT, join(modulo, a, b))
    if kind == 13:
        a = under()
        if r.randrange(2):
            return Tree(a.at(POSTFIX) + "%", POSTFIX, join(lambda x: div(x, Q(100)), a))
        b = under()
        return Tree(a.at(POSTFIX) + "%" + gap + r.choice(["of ", "OF "]) + b.at(SIGNED), POWER,
                    join(lambda x, y: mul(div(x, Q(100)), y), a, b))
    if kind == 14:
        a = r.choice([small_whole(r), number(r)])
        return Tree(a.at(POSTFIX) + "!", POSTFIX, join(lambda x: function("factorial", [x]), a))
    if kind == 15:
        a = under()
        return Tree("(" + a.text + ")", PRIMARY, a.value)
    if kind == 16:
        name, args = r.choice(WHOLE), [small_whole(r)]
    elif kind == 17:
        name, args = r.choice(PAIR), [under(), under()]
        if r.randrange(2):
            name, args = r.choice(WHOLE_PAIR), [small_whole(r), small_whole(r)]
    elif kind == 18:
        name, args = r.choice(MANY), [under() for _ in range(r.randrange(1, 6))]
    else:
        name, args = r.choice(REAL), [under()]
    written = r.choice([name, name, name.upper(), name.capitalize()])
    return Tree(written + "(" + ("," + gap).join(a.text for a in args) + ")", PRIMARY,
                join(lambda *xs: function(name, list(xs)), *args))


def modulo(a, b):
    """a - b floor(a/b): Knuth, The Art of Computer Programming 1, 1.2.4."""
    return sub(a, mul(b, floor(div(a, b))))


# ---- conversions, from the primary definitions ----

INCH = Q("0.0254")
FOOT = 12 * INCH
MILE = 5280 * FOOT
POUND = Q("0.45359237")
GRAVITY = Q("9.80665")
POUND_FORCE = POUND * GRAVITY
GALLON = 231 * INCH ** 3 * 1000                                  # in litres
HOUR = Q(3600)
UNITS = {
    "length": {"m": Q(1), "km": Q(1000), "cm": Q(1, 100), "mm": Q(1, 1000), "mi": MILE, "yd": 3 * FOOT, "ft": FOOT,
               "in": INCH, "nmi": Q(1852)},
    "mass": {"kg": Q(1), "g": Q(1, 1000), "mg": Q(1, 10 ** 6), "lb": POUND, "oz": POUND / 16, "t": Q(1000), "st": 14 * POUND},
    "time": {"s": Q(1), "min": Q(60), "hr": HOUR, "d": 24 * HOUR, "wk": 168 * HOUR, "yr": Q("365.25") * 24 * HOUR},
    "data": dict([("B", Q(1))] + [(p + "B", Q(1000) ** (i + 1)) for i, p in enumerate("kMGTP")]
                 + [(p + "iB", Q(1024) ** (i + 1)) for i, p in enumerate("KMGTP")]),
    "speed": {"m/s": Q(1), "km/h": 1000 / HOUR, "mph": MILE / HOUR, "kn": 1852 / HOUR},
    "area": {"m2": Q(1), "km2": Q(10 ** 6), "ha": Q(10 ** 4), "ac": 43560 * FOOT ** 2, "ft2": FOOT ** 2},
    "volume": {"L": Q(1), "mL": Q(1, 1000), "gal": GALLON, "qt": GALLON / 4, "pt": GALLON / 8, "cup": GALLON / 16,
               "tbsp": GALLON / 256, "tsp": GALLON / 768},
    # The IT calorie is 4.1868 J, and a BTU heats a pound by 1 F as an IT calorie does a gram by 1 C.
    "energy": {"J": Q(1), "kJ": Q(1000), "cal": Q("4.184"), "kcal": Q(4184), "Wh": HOUR, "kWh": 1000 * HOUR,
               "BTU": Q("4.1868") * POUND * 1000 * Q(5, 9), "eV": Q("1.602176634e-19")},
    "pressure": {"Pa": Q(1), "kPa": Q(1000), "bar": Q(10 ** 5), "atm": Q(101325), "psi": POUND_FORCE / INCH ** 2,
                 "mmHg": Q("13595.1") * GRAVITY / 1000, "torr": Q(101325, 760)},
    "frequency": {"Hz": Q(1), "kHz": Q(10 ** 3), "MHz": Q(10 ** 6), "GHz": Q(10 ** 9)},
    "force": {"N": Q(1), "kN": Q(1000), "lbf": POUND_FORCE, "dyn": Q(1, 10 ** 5), "kgf": GRAVITY},
    "power": {"W": Q(1), "kW": Q(10 ** 3), "MW": Q(10 ** 6), "hp": 550 * FOOT * POUND_FORCE, "mW": Q(1, 1000)},
    "fuel": {"km/L": Q(1), "mpg": MILE / 1000 / GALLON, "L/100km": None},
    "density": {"kg/m3": Q(1), "g/cm3": Q(1000), "g/mL": Q(1000), "kg/L": Q(1000), "lb/ft3": POUND / FOOT ** 3},
    "light": {"lx": Q(1), "fc": 1 / FOOT ** 2, "lm/m2": Q(1), "ph": Q(10 ** 4)},
    "viscosity": {"Pa·s": Q(1), "mPa·s": Q(1, 1000), "P": Q(1, 10), "cP": Q(1, 1000)},
    # Parts of a half turn, which is pi; the radian is apart.
    "angle": {"rad": None, "deg": Q(1, 180), "grad": Q(1, 200), "arcmin": Q(1, 180 * 60), "arcsec": Q(1, 180 * 3600)},
    "temperature": {"C": None, "F": None, "K": None},
}
SHOWN = {"C": "°C", "F": "°F"}


def converted(x, category, a, b):
    if category == "temperature":
        c = {"C": x, "F": (x - 32) * Q(5, 9), "K": x - Q("273.15")}[a]
        if c < Q("-273.15"):
            raise Undefined
        return {"C": c, "F": c * Q(9, 5) + 32, "K": c + Q("273.15")}[b]
    if category == "fuel":
        if x < 0 or (x == 0 and "L/100km" in (a, b)):
            raise Undefined
        base = 100 / x if a == "L/100km" else x * UNITS[category][a]
        return 100 / base if b == "L/100km" else base / UNITS[category][b]
    if category == "angle" and "rad" in (a, b) and a != b:
        if x == 0:
            return Q(0)
        if a == "rad":
            return div(x / UNITS[category][b], pi())
        return mul(x * UNITS[category][a], pi())
    if a == b:
        return x
    return x * UNITS[category][a] / UNITS[category][b]


def conversion(r):
    category = r.choice(list(UNITS))
    a, b = r.choice(list(UNITS[category])), r.choice(list(UNITS[category]))
    kind = r.randrange(5)
    if kind == 0:
        text = str(r.randrange(1000))
    elif kind == 1:
        text = "%.*f" % (r.randrange(1, 12), r.uniform(0, 500))
    elif kind == 2:
        text = "{:,}".format(r.randrange(10 ** r.randrange(1, 15))) + r.choice(["", ".5", ".25"])
    elif kind == 3:
        text = "%.*e" % (r.randrange(17), r.uniform(1, 10) * 10.0 ** r.randrange(-300, 300))
    else:
        text = r.choice(["-40", "-459.67", "-273.15", "32", "98.6", "0", "0.1", "300", "273.16", "-1", "-273.1500000000001", "1e-300"])
    if r.randrange(4) == 0 and category in ("length", "temperature", "force") and text[0] != "-":
        text = "-" + text
    x = Q(text.replace(",", ""))

    def value():
        v = converted(x, category, a, b)
        d = to_f64(v)
        if d == 0 and x != 0 and category != "temperature":
            raise Undefined
        return v

    line = r.choice(["", "", "convert ", "What is "]) + text + r.choice(["", " "]) + a + r.choice([" to ", " in ", " TO "]) + b
    if to_f64(x) == 0 and x != 0:
        return line, Skip(), None
    text_of = show(to_f64(x)) + " " + SHOWN.get(a, a) + " = "
    return line, value_of(value), (text_of, " " + SHOWN.get(b, b))


def cases(seed, count):
    r = random.Random(seed)
    out = []
    while len(out) < count:
        if r.randrange(4) == 0:
            line, value, frame = conversion(r)
        else:
            t = tree(r, r.randrange(1, 5))
            line, value, frame = t.text, t.value, ("", "")
            if len(line) > 4096:
                continue
        if isinstance(value, Skip):
            continue
        if not isinstance(value, Exception):
            value = value_of(lambda v=value: to_f64(v))
        if isinstance(value, Skip):
            continue
        out.append((line, value, frame))
    return out


def job(arguments):
    seed, count, run = arguments
    made = cases(seed, count)
    done = subprocess.run(run, input="".join(c[0] + "\n" for c in made).encode(), capture_output=True, check=True)
    lines = done.stdout.decode().split("\n")
    wrong, values, open_ones = [], 0, []
    if len(lines) != len(made) + 1:
        return [("(%d lines for %d)" % (len(lines) - 1, len(made)), "", "")], 0, []
    for (text, value, frame), line in zip(made, lines):
        _, got, bits = line.rsplit("\t", 2)
        if got in ("ERR This cannot be computed exactly", "ERR This would take too long to compute"):
            if not isinstance(value, Exception):
                open_ones.append((text, show(value), got))
            continue
        if isinstance(value, Exception):
            if not got.startswith("ERR "):
                wrong.append((text, "no value (%s)" % type(value).__name__, got))
            elif isinstance(value, Overflow) and got != "ERR Result is too large":
                wrong.append((text, "too large", got))
            continue
        values += 1
        want = "%016x" % (struct.unpack("<Q", struct.pack("<d", value + 0.0))[0])
        if bits != want or got != frame[0] + show(value) + frame[1]:
            wrong.append((text, want + " " + frame[0] + show(value) + frame[1], bits + " " + got))
    return wrong, values, open_ones


PLOTS = ("sin(x)", "tan(x)", "x^2-3x+1", "1/x", "1/(x-0.3)", "x!", "sin(1/x)", "floor(10x)", "exp(x)", "sin(100x)", "ln(x)", "x^x",
         "atan(50x)", "2^x % 3", "sqrt(x^2-2)", "x % 0.01", "totient(floor(abs(x)))", "floor(sin(x)^2+cos(x)^2)")


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--count", type=int, default=60000)
    p.add_argument("--seed", type=int, default=1)
    p.add_argument("--jobs", type=int, default=6)
    p.add_argument("--run", default="build/answers")
    p.add_argument("--write", type=int, metavar="N", help="only write N texts, and plots after them, for another target")
    p.add_argument("--refused", action="store_true", help="list the texts with a value that were refused")
    o = p.parse_args()
    if o.write:
        print("\n".join(c[0] for c in cases(o.seed, o.write)))
        print("\n".join("plot " + p for p in PLOTS))
        return 0
    each = max(1, o.count // (4 * o.jobs))
    work = [(o.seed * 1000003 + i, each, o.run.split()) for i in range(4 * o.jobs)]
    with multiprocessing.Pool(o.jobs) as pool:
        results = pool.map(job, work, 1)
    wrong = [w for r in results for w in r[0]]
    for text, want, got in wrong[:25]:
        print("%s\n    want %s\n    got  %s" % (text, want, got))
    refused = [w for r in results for w in r[2]]
    if o.refused:
        for text, want, got in refused:
            print("refused: %s = %s" % (text, want))
    print("%d texts, %d with a value, %d more that were refused as not computable, %d wrong" % (
        each * len(work), sum(r[1] for r in results), len(refused), len(wrong)))
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
