# PLF lab: value, step, and type

The portable labs implement natural literals, booleans, numeric addition, variables, and conditionals. The executed case specializes a known offset while leaving a runtime guard and input residual. Type inference, control, evaluation, and specialization are separate operations. Python represents mathematical integers; the Rust lab reports overflow outside the representable u64 range. The shared examples use only small nonnegative numbers.

From the repo root:

```sh
python3 labs/plf/plf.py
python3 labs/plf/plf.py --test
cargo run --quiet --offline --locked --manifest-path labs/plf/Cargo.toml
cargo test --offline --locked --manifest-path labs/plf/Cargo.toml
cd labs/plf && rocq compile Folding.v
```

Both programs print **12** and **17**, one result per line. The tests separately exercise preservation along a trace, rejection of an invalid operand, and specialization on 40 inputs. The Rocq file is smaller: a kernel-checked theorem for constant folding in the natural-number addition fragment, with a tiny checker soundness proof for that fragment. It does not verify the Python or Rust programs or the full STLC. Run it with Rocq 9.0+; no extra libraries are needed.
