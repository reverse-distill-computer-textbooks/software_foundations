# SLF lab: update one owned cell under a separate frame

Run from the repository root:

```sh
python3 labs/slf/frame.py
python3 labs/slf/frame.py --test
cargo run --quiet --offline --locked --manifest-path labs/slf/Cargo.toml
cargo test --offline --locked --manifest-path labs/slf/Cargo.toml
cd labs/slf && rocq compile LocalWrite.v
```

Both demos print `7=4 12=8`: one update on an owned location and one frame lookup unchanged. Programs reject overlapping fragments and writes into the frame. Their tests check 108 write choices across finite small heap splits, plus explicit negative cases.

The Rocq file models heaps as pointwise lookups and gives three results: pointwise equality for updating before/after left-biased merge; disjointness retained when updating an already owned cell; and unchanged frame reads under the disjointness premise. It only needs the standard library. It is not a proof about the Python or Rust source, concurrent effects, allocation, deallocation, or the book's whole semantics. The merge-equality fact alone doesn't require disjointness; the unchanged-frame and disjointness results do.
