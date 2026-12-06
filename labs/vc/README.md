# A bounded linked-list model and an unbounded list theorem

Python and Rust represent nodes in a safe vector, using optional indices as links. They reverse links in place and check after every step that the two chains are disjoint, acyclic, cover the allocated indices, and reconstruct the input as the reversed visited values followed by the remaining suffix. The suite covers 364 lists of length 0–5 over three values, including duplicates.

Rocq proves a related accumulator theorem for every finite mathematical list. It does **not** prove ownership, allocation behavior, pointer bounds, or any C implementation. This standalone proof requires Rocq 9.0+ with Stdlib, not VST or CompCert. The actual book's VST scripts require the upstream matching dependencies.

```sh
python3 labs/vc/model.py
rustc --edition=2021 -D warnings labs/vc/model.rs -o /tmp/vc-model
/tmp/vc-model
rocq compile labs/vc/Model.v
sh labs/vc/check.sh
```
