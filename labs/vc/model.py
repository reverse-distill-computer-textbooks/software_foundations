from itertools import product

def traverse(nodes, current):
    seen, values = set(), []
    while current is not None:
        assert current not in seen and 0 <= current < len(nodes)
        seen.add(current)
        value, current = nodes[current]
        values.append(value)
    return values, seen

def reverse_in_place(values):
    nodes = [(value, i+1 if i+1 < len(values) else None)
             for i,value in enumerate(values)]
    prev, current = None, 0 if nodes else None
    while current is not None:
        value, next_node = nodes[current]
        nodes[current] = (value, prev)
        prev, current = current, next_node
        rev_prefix, prefix_nodes = traverse(nodes, prev)
        suffix, suffix_nodes = traverse(nodes, current)
        assert not (prefix_nodes & suffix_nodes)
        assert len(prefix_nodes | suffix_nodes) == len(nodes)
        assert rev_prefix[::-1] + suffix == values
    result, owned = traverse(nodes, prev)
    assert len(owned) == len(nodes)
    return result

for n in range(6):
    for seq in product(range(3), repeat=n):
        xs = list(seq)
        assert reverse_in_place(xs) == xs[::-1]
print("364 list reversals checked for contents, disjointness, and coverage.")
