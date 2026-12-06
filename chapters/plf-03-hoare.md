# Hoare Logic, Part I

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/Hoare.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## Read assignment backward

A state assertion is a predicate. A partial-correctness triple says that any execution terminating from a state satisfying the precondition meets the postcondition. Assignments use substitution into the *postcondition*: update the state conceptually before testing what must have been true beforehand. Sequential triples connect at an intermediate assertion. Conditionals strengthen the precondition of each arm with the appropriate guard fact; consequence lets you strengthen the precondition or weaken the postcondition.

**Worked case.** To verify `x := x+3; y := x-1` against `y=6` over mathematical integers, substitute backward. Just before the second assignment the requirement is `x-1=6`; before both, `(x+3)-1=6`, or `x=4`. This avoids confusing old `x` with the assigned value. An invariant is the assertion carried around the loop; the exit proof uses both the invariant and the negation of the guard.

**Check yourself.** Is a triple with a false postcondition evidence of an impossible program? Only if you separately know it terminates from a permitted state. A diverging command satisfies every partial-correctness postcondition.

[Run the companion lab](../labs/plf/README.md)
