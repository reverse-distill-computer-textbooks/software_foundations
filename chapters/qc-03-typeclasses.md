# Typeclasses for test infrastructure

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/qc-current/Typeclasses.html) · [Version 2.1 release](https://softwarefoundations.cis.upenn.edu/qc-current/index.html)

## Classes, instances, and search
A class is a record carrying operations and sometimes laws. An instance provides the dictionary, while parameterized instances assemble dictionaries for composite types. For example, a list generator can use another dictionary for elements. Resolution fills implicit arguments; it does not sample data itself. Distinguish the dictionary chosen by resolution from the distribution it implements.

## Design the default, not just the type
A generic generator can be total and still be poor for a property. A generator for a `list nat` that always returns the empty list is computationally well-typed yet never explores duplicates. A separate explicit generator that produces small bounded elements creates more collisions and should be chosen deliberately for detecting loss of multiplicities. If search is slow or loops, inspect premises for an instance that recursively demands itself without structural decrease; local or explicit instances can avoid the cycle.

**Worked example.** A printer for lists depends on a printer for each element type. A property about list lengths also needs a generator, but does not depend on how you print a passing case. Keep those dictionaries separate so changing diagnostics cannot silently change inputs.

**Check yourself.** Does finding a candidate instance prove its distribution is good? No. Instance resolution only builds a dictionary satisfying its type; any probabilistic claim needs a separate measure or theorem.

[Run the finite property-checking lab](../labs/qc/README.md)
