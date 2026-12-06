# Case study: a typed imperative language

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/qc-current/TImp.html) · [Version 2.1 release](https://softwarefoundations.cis.upenn.edu/qc-current/index.html)

## Preserve typing during generation
Successful stress tests of a soundness property need interesting well-typed inputs. Blind syntax generation followed by a typing filter often spends most of its time discarding impossible cases. A type-directed generator starts with a context, expected result type, and size. It can choose variables of that type, choose compatible constructors, and recurse on subexpressions with their required types.

## Use compatible states and shrinks
The generated store must contain compatible values for each identifier used. Type preservation is conditional on evaluating from such a state. A structural shrinker that replaces a boolean guard with a numeric literal may create invalid inputs instead of simpler counterexamples. Shrink the guard within Bool, or prune the conditional to a well-typed branch.

**Worked example.** Suppose `x:Nat` and `flag:Bool`. To generate a Nat conditional, select a Bool guard such as `flag` and Nat arms such as `x+1` and `0`. Draw a numeric value for x and a boolean for flag. Assert that evaluating the resulting expression returns a numeric value, and separately define how a bounded evaluator represents timeout.

**Check yourself.** Can precondition-based testing alone guarantee that the generator reaches every well-typed shape? No. Sound generation means generated terms are valid; coverage or completeness asks which valid terms can be generated.

[Run the finite property-checking lab](../labs/qc/README.md)
