from itertools import product

PROGRAM = (("public", 2), ("private", 7), ("public", 3))

def run(program, public, private):
    for label, amount in program:
        if label == "public":
            public += amount
        elif label == "private":
            private += amount
        else:
            raise ValueError("unknown operation")
    return public, private

for p, h1, h2 in product(range(8), repeat=3):
    out1, out2 = run(PROGRAM, p, h1), run(PROGRAM, p, h2)
    assert out1[0] == out2[0] == p + 5
    assert out1[1] == h1 + 7 and out2[1] == h2 + 7
print("512 finite public-equivalence cases passed.")
