# Matched lab: ordering versus multiplicity

Insertion sort has two distinct proof obligations: preserve every occurrence, and order the resulting sequence. Both executable programs independently check ordered output and multiplicity for every list of length 0–5 over {0,1,2}, 364 cases. The Rocq file proves insertion and full sorting preserve permutations over **all** finite natural-number lists; it checks order only for one definitional example. Compare this deliberately partial proof coverage with the upstream chapter's full approach to proving sortedness.

```sh
python3 labs/vfa/model.py
rustc --edition=2021 -D warnings labs/vfa/model.rs -o /tmp/vfa-model
/tmp/vfa-model
rocq compile labs/vfa/Model.v
```

Use Rocq 9.0 or later with Stdlib. The Python and Rust models are original and not extracted OCaml. Run `sh labs/vfa/check.sh` to avoid generated files in the source tree. As a follow-up, use a deliberately duplicate-heavy list and show why converting both lists to sets would make the wrong assertion pass.
