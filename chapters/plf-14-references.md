# Typing Mutable References

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/References.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## Type the store as well as the term

References turn reduction into a transition on pairs of a term and a store. A location is an address-like identifier, not the current value at that location. Allocation creates a fresh slot and extends the store typing. Assignment replaces a value without changing the slot's declared type; dereference uses the store typing and the store's consistency with it. Preservation quantifies over an extended store typing rather than requiring the original one to include addresses not yet allocated.

**Worked case.** After `r = ref 0; s = r; s := 8`, both names refer to one slot. Reading `!r` returns 8, so a rewiring that copied only the current value of the reference would change behavior. If mutable `Ref Cat` could be used as `Ref Animal`, a dog could be written through the widened reference, violating a later read expecting Cat. Unrestricted mutable references are invariant in their contents; separate read-only or write-only views may vary.

**Check yourself.** How can references introduce nontermination without a primitive fixed point? After allocation, store a function which calls the function currently in that same location. Reading and calling it repeats indefinitely.

[Run the companion lab](../labs/plf/README.md)
