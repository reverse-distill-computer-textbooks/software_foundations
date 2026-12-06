"""Independent Nat/Bool expressions. Tuples are syntax trees, not Python evaluation."""
import argparse
import unittest

def n(x): return ("nat", x)
def b(x): return ("bool", x)
def v(x): return ("var", x)
def add(x, y): return ("add", x, y)
def choose(c, x, y): return ("if", c, x, y)

def infer(t, env):
    match t:
        case ("nat", _): return "nat"
        case ("bool", _): return "bool"
        case ("var", k): return env.get(k)
        case ("add", x, y): return "nat" if infer(x, env) == infer(y, env) == "nat" else None
        case ("if", c, x, y):
            a, z = infer(x, env), infer(y, env)
            return a if infer(c, env) == "bool" and a == z else None
    raise ValueError(t)

def step(t, env):
    match t:
        case ("nat", _) | ("bool", _): return None
        case ("var", k): return env[k]
        case ("add", ("nat", a), ("nat", z)): return n(a+z)
        case ("add", ("nat", a), y):
            following = step(y, env)
            if following is not None: return add(n(a), following)
        case ("add", x, y):
            following = step(x, env)
            if following is not None: return add(following, y)
        case ("if", ("bool", g), x, y): return x if g else y
        case ("if", c, x, y):
            following = step(c, env)
            if following is not None: return choose(following, x, y)
    raise ValueError("stuck non-value")

def evaluate(t, env):
    while True:
        following = step(t, env)
        if following is None: return t
        t = following

def specialize(t, env):
    match t:
        case ("nat", _) | ("bool", _): return t
        case ("var", k): return env.get(k, t)
        case ("add", x, y):
            a, z = specialize(x, env), specialize(y, env)
            return n(a[1]+z[1]) if a[0] == z[0] == "nat" else add(a, z)
        case ("if", c, x, y):
            g = specialize(c, env)
            if g[0] == "bool": return specialize(x if g[1] else y, env)
            return choose(g, specialize(x, env), specialize(y, env))
    raise ValueError(t)

DEMO = choose(v("fast"), add(v("offset"), n(2)), add(v("offset"), v("x")))

class PlfTests(unittest.TestCase):
    def test_preservation_on_closed_trace(self):
        term = choose(b(True), add(n(5), n(6)), n(0))
        while term is not None:
            self.assertEqual(infer(term, {}), "nat")
            term = step(term, {})
        self.assertEqual(evaluate(choose(b(True), add(n(5), n(6)), n(0)), {}), n(11))

    def test_stuck_and_rejection(self):
        bad = add(b(True), n(1))
        self.assertIsNone(infer(bad, {}))
        with self.assertRaises(ValueError):
            step(bad, {})

    def test_specialization_across_input_grid(self):
        residual = specialize(DEMO, {"offset": n(10)})
        for fast in (True, False):
            for x in range(20):
                env = {"fast": b(fast), "x": n(x)}
                self.assertEqual(evaluate(DEMO, env | {"offset": n(10)}), evaluate(residual, env))

if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--test", action="store_true")
    args = p.parse_args()
    if args.test:
        unittest.main(argv=["plf.py"])
    else:
        residual = specialize(DEMO, {"offset": n(10)})
        for fast in (True, False):
            print(evaluate(residual, {"fast": b(fast), "x": n(7)})[1])
