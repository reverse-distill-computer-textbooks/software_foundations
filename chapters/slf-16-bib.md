# Bibliography and reading paths

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/Bib.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Read each source's resource model

Start from the official bibliography and check the definitions of heap extension, fault, pure assertions, and resource weakening. Similar notations can denote different models. Write those choices next to a theorem before applying it to a new language or proof library.

## Worked example

Compare an exact finite map to an affine heap model. Both can support local reasoning, yet one distinguishes a heap holding only a from a larger heap partly owned by the caller; the other can permit discarding some elements. A derivation that silently uses dropping will not transfer unchanged.

## Check yourself

Do two papers using `P * Q` necessarily prove the same frame rule? No. Identify resource composition and what each triple promises about effects before comparing.

[Run the local-ownership lab](../labs/slf/README.md)
