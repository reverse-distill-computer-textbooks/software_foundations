"""Finite property checks: stand-alone teaching lab, not the QuickChick plugin."""
from collections import Counter
from itertools import product
import unittest
import sys

def insertion_sort(xs):
    out = []
    for x in xs:
        i = len(out)
        out.append(x)
        while i and x < out[i - 1]:
            out[i] = out[i - 1]
            i -= 1
        out[i] = x
    return out

def mutant(xs):
    return sorted(set(xs))

def ordered(xs):
    return all(a <= b for a, b in zip(xs, xs[1:]))

def contract(xs, ys):
    return ordered(ys) and Counter(xs) == Counter(ys)

def corpus():
    for n in range(5):
        for values in product(range(3), repeat=n):
            yield list(values)

def fails(xs):
    return not contract(xs, mutant(xs))

def shrink_deleting(xs):
    if not fails(xs):
        raise ValueError("not a failing case")
    while True:
        for i in range(len(xs)):
            candidate = xs[:i] + xs[i + 1:]
            if fails(candidate):
                xs = candidate
                break
        else:
            return xs

class CheckTests(unittest.TestCase):
    def test_domain_and_sort(self):
        self.assertEqual(len(list(corpus())), 121)
        self.assertTrue(all(contract(xs, insertion_sort(xs)) for xs in corpus()))

    def test_weak_and_strong_mutation_checks(self):
        self.assertTrue(all(ordered(mutant(xs)) for xs in corpus()))
        self.assertEqual(next(xs for xs in corpus() if fails(xs)), [0, 0])
        self.assertFalse(contract([1, 2, 2], [1, 1, 2]))

    def test_deletion_local_minimum(self):
        small = shrink_deleting([2, 1, 2, 0])
        self.assertEqual(small, [2, 2])
        self.assertTrue(fails(small))
        self.assertTrue(all(not fails(small[:i] + small[i + 1:]) for i in range(len(small))))
        with self.assertRaises(ValueError):
            shrink_deleting([2, 1, 0])

if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        unittest.main(argv=["qc.py"])
    else:
        print("cases:", sum(1 for _ in corpus()))
        print("first mutant failure:", *next(xs for xs in corpus() if fails(xs)))
        print("deletion shrink:", *shrink_deleting([2, 1, 2, 0]))
