# A public-view noninterference lab

This toy language has two operations, each adding to one of two counters. Its allowed observer sees only the final public counter. The Python/Rust programs compare 512 initial triples for a fixed three-operation program. The Rocq theorem checks **every** finite instruction list and arbitrary mathematical initial values under the abstract semantics. The Rust example is bounded and does not model mathematical arithmetic outside those inputs.

Neither result proves execution time, machine traces, scheduler observations, real system security, or control-flow noninterference. The language intentionally has no input parsing, filesystem, network, or secret-dependent control flow.

```sh
python3 labs/sec/model.py
rustc --edition=2021 -D warnings labs/sec/model.rs -o /tmp/sec-model
/tmp/sec-model
rocq compile labs/sec/Model.v
sh labs/sec/check.sh
```

The Rocq model requires 9.0+ with Stdlib. The check script compiles into temporary storage.
