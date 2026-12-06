# The QuickChick command-line workflow

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/qc-current/QuickChickTool.html) · [Version 2.1 release](https://softwarefoundations.cis.upenn.edu/qc-current/index.html)

## Organize test runs
The source-driven runner can discover test annotations, group related cases into sections, and exercise annotated variants. A developer should be able to reproduce a specific run, including plugin version, selected section, size bound, seed (if applicable), and success/discard budget. Keep one small smoke run for rapid feedback and a slower coverage run separately.

## Learn from surviving mutations
Intentionally substitute a plausible wrong implementation. If the property suite cannot detect the introduced fault, inspect what input or observation is absent. Some mutants are equivalent for the tested domain; survival is not automatically a defect in the test. Apply changes only in a controlled test build, not in released code.

**Worked example.** A list-sort mutant drops duplicates. The weak sortedness-only predicate misses it for every finite input; adding per-value multiplicity kills it on `[0,0]`. The companion lab prints outputs from both checks, so the example distinguishes an underpowered specification from a generator that simply never draws duplicates.

**Check yourself.** Does a failing mutant establish that the implementation is correct? No. It demonstrates that the test recognizes that particular defect, under the cases explored.

[Run the finite property-checking lab](../labs/qc/README.md)
