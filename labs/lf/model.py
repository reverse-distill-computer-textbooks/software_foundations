"""Executable comparisons; assertions are not universal proofs."""
def double_nat(n):
    return 2*n

def map_flag(bits):
    return [not b for b in bits]

def lookup_after_write(initial, key, value, query):
    return value if query == key else initial.get(query)

def evolve(fuel, remaining, count=0):
    """Unit-fuel synthetic Imp-style loop; None is exhaustion."""
    while fuel:
        if not remaining:
            return count
        remaining -= 1
        count += 1
        fuel -= 1
    return None

for n in range(65):
    assert double_nat(n+1) == double_nat(n)+2
    assert evolve(n,n) is None
    assert evolve(n+1,n) == n
    assert evolve(n+2,n) == n
for bits in ([], [True], [False,True,False]):
    assert map_flag(map_flag(bits)) == bits
assert lookup_after_write({1:4,2:5},1,9,1) == 9
assert lookup_after_write({1:4,2:5},1,9,2) == 5
assert lookup_after_write({},1,9,2) is None
print("Checks passed: doubling, involution, map updates, bounded evaluation.")
