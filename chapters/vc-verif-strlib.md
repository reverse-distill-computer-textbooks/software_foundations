# String Functions

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/Verif_strlib.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## Setup

Use the matching target AST and assert the layout of character arrays. The logic distinguishes the abstract payload from the buffer capacity and terminator.

## Terminator representation

A C string occupies bytes ending in the first zero byte. Embedded zeros cannot be payload under ordinary C string semantics; remaining allocation may extend beyond the terminator.

## Content reasoning

Connect the byte representation to a logical sequence and bounds. Check what is guaranteed about nonzero prefix bytes when reading up to the terminator.

## Function contracts and size_t

Length is measured in bytes before the terminator. Copy requires readable source, enough writable destination space including zero, and nonoverlap when required by the contract. Target-sized size_t needs target-specific range reasoning.

## Length proof

Maintain current index and know the already-scanned prefix was nonzero. The terminator bound ensures that the next read is legal while the search continues.

## Copy proof

Maintain a prefix already copied and sufficient remaining capacity. Copying only payload bytes omits the required terminator. Spatial assertions are not generally injective as abstract values, so avoid deriving byte equality from them without the appropriate hypotheses.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
