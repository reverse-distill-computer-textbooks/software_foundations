from collections import Counter
from itertools import product

def insert(x, xs):
    if not xs or x <= xs[0]:
        return [x] + xs
    return [xs[0]] + insert(x, xs[1:])

def insertion_sort(xs):
    return insert(xs[0], insertion_sort(xs[1:])) if xs else []

for length in range(6):
    for seq in product(range(3), repeat=length):
        xs = list(seq)
        result = insertion_sort(xs)
        assert all(x <= y for x,y in zip(result, result[1:]))
        assert Counter(result) == Counter(xs)
assert insertion_sort([2,0,2,1]) == [0,1,2,2]
print("Sortedness and bag preservation passed on 364 finite lists.")
