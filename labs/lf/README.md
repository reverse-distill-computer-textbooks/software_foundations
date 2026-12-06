# Logical Foundations: matched study lab

This original lab ties together structural induction, higher-order list processing, functional update, and a small fuel-bound evaluator. Python and Rust **test** concrete vectors. Rocq proves universal theorems over its natural numbers, Boolean lists, and abstract maps; the proof is not inferred from either program's passing tests. Python and Rust are independent companion models, not output from extraction. Rust arithmetic only models mathematical naturals over the bounded test inputs.

```sh
python3 labs/lf/model.py
rustc --edition=2021 -D warnings labs/lf/model.rs -o /tmp/lf-model
/tmp/lf-model
rocq compile labs/lf/Model.v
```

Use Rocq 9.0 or later with its Stdlib package. The checked file prints assumptions for all six theorems. Compare fuel n (exhaustion), n+1 (success), and n+2 (the same answer): the extra unit pays for testing the zero case. None under too little fuel is not proof of divergence. Run `sh labs/lf/check.sh` to place the generated files in a temporary directory.
