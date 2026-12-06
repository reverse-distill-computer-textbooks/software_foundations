#!/bin/sh
set -eu
cd "$(dirname "$0")"
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
python3 model.py
rustc --edition=2021 -D warnings model.rs -o "$out/model"
"$out/model"
cp Model.v "$out/Model.v"
(cd "$out" && rocq compile Model.v)
