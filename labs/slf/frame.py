"""Disjoint exclusive heaps and one checked owned-cell update."""
import sys
import unittest
from itertools import product


def framed_write(owned, frame, target, value):
    if owned.keys() & frame.keys():
        raise ValueError("overlapping heaps")
    if target not in owned:
        raise ValueError("unowned address")
    updated = owned | {target: value}
    return updated | frame


class FrameTests(unittest.TestCase):
    def test_frames_and_locality(self):
        # 3^4 assignments of four modeled addresses to absent/owned/frame.
        exercised = 0
        for marks in product(range(3), repeat=4):
            owned = {i: i + 10 for i, mark in enumerate(marks) if mark == 1}
            frame = {i: i + 20 for i, mark in enumerate(marks) if mark == 2}
            for target in owned:
                old = owned | frame
                result = framed_write(owned, frame, target, 99)
                self.assertEqual(result, old | {target: 99})
                self.assertEqual(owned[target], target + 10)
                self.assertTrue(all(result[k] == x for k, x in frame.items()))
                exercised += 1
        self.assertEqual(exercised, 108)

    def test_negative_exclusive_checks(self):
        with self.assertRaisesRegex(ValueError, "overlapping"):
            framed_write({1: 0}, {1: 0}, 1, 2)
        with self.assertRaisesRegex(ValueError, "unowned"):
            framed_write({1: 0}, {2: 0}, 2, 2)


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        unittest.main(argv=["frame.py"])
    else:
        result = framed_write({7: 3}, {12: 8}, 7, 4)
        print(" ".join(f"{k}={v}" for k, v in sorted(result.items())))
