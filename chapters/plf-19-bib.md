# Bibliography and reading paths

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/Bib.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## Follow definitions back to their sources

Use the official chapter bibliography for scholarly attribution, and compare each source's judgment, evaluation strategy, and effect model before importing a lemma. A theorem stated for closed terms may not transfer to open programs. A theorem for deterministic evaluation may not express nondeterministic traces, and a typed substitution lemma may use different conventions about binders.

**Worked case.** Compare semantic safety in the normalization chapter with syntactic progress plus preservation in the earlier STLC material. Both can support a no-stuck claim, but they prove different intermediate properties. Write a small dependency table listing which hypotheses certify your result; avoid combining lemmas whose assumptions disagree.

**Check yourself.** When reading a proof that “every typed program evaluates,” ask whether “evaluates” means at least one step, reaches a value, or has no infinite paths. Those sentences encode progress, weak normalization, and strong normalization respectively and have different consequences.

[Run the companion lab](../labs/plf/README.md)
