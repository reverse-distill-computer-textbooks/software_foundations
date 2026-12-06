# Bibliography: reading bridges

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/qc-current/Bib.html) · [Version 2.1 release](https://softwarefoundations.cis.upenn.edu/qc-current/index.html)

## Compare theories and tools by their claims
Start from the official bibliography for original sources on property testing, mechanized testing and proof, test data generation, and mutation. Read each paper's model before comparing conclusions: random sampling, bounded enumeration and systematic symbolic search report different coverage. A published evaluation may measure time to first failure on one generator; it is not automatically a general completeness guarantee.

**Worked example.** Contrast a randomized test run that checks 121 sampled lists with deterministic enumeration of all 121 lists up to length 4 over `{0,1,2}`. Only the latter covers that entire finite domain by construction, but even it says nothing directly about lengths 5 or 10. Prove a theorem separately if the all-length claim matters.

**Check yourself.** When a tool calls a generator “complete,” ask complete with respect to which size budget, support, and mathematical input representation.

[Run the finite property-checking lab](../labs/qc/README.md)
