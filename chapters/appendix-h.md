# H · Logical Representations of Sentence Meaning

[Authors’ web appendix H](https://web.stanford.edu/~jurafsky/slp3/H.pdf)

## H.1 Choose a representation that supports a real query

A formal meaning should enable tasks such as checking an assertion, testing inference, or preserving different readings. Pick enough expressive power for the intended distinctions; adding unrestricted operators can make inference expensive or undecidable.

## H.2 Give statements truth conditions

A model supplies a domain and interpretations for symbols. A sentence is true relative to that model, not merely because it looks grammatical. Distinguish being true in one model from being entailed by every model of a knowledge base.

## H.3 Use first-order structures for relational claims

First-order logic can distinguish entities, properties, and relations while quantifying over individuals. It does not automatically solve lexical ambiguity or determine the domain from text; these are separate modeling choices.

### H.3.1 Build terms, predicates, and formulas distinctly

Constants and variables denote objects, functions return objects, and predicates form truth-valued atomic formulas. Keep argument roles and arities explicit: the two places in Owns(owner, item) are not interchangeable.

### H.3.2 Choose quantifier scope consciously

“Each student borrowed some book” permits different books; “There is a book every student borrowed” requires one shared book. Translate each separately and use a countermodel to see why swapping quantifiers changes truth.

### H.3.3 Compose semantic functions by substitution

A lambda binds a variable so an expression can take an argument, as in applying λx.Sleep(x) to Jo. Rename bound variables where necessary before substitution to avoid accidentally binding a variable from the argument.

### H.3.4 Determine truth using assignments and interpretation

Evaluate an open formula with an assignment of values to its free variables; quantifiers vary the assignment over the model domain. For existence, find a witness; for universality, one counterexample is enough to show falsity.

### H.3.5 Ask whether a conclusion follows, not just whether it is possible

A conclusion is entailed if no model satisfies the premises while falsifying it. Separate proof rules from heuristics for finding proofs; failure to find one under a resource limit is not proof of the negation.

## H.4 Represent events so modifiers have a target

Introduce a variable for the event and describe its participants, place and manner as properties or roles. An event representation makes “Jo arrived early” entail a less specific arrival statement by dropping the time condition, under the same event interpretation.

## H.5 Use a restricted vocabulary for structured concepts

Description logics model categories and roles with controlled constructors such as intersection and value restrictions. Their restrictions enable systematic classification and consistency checks; select the fragment according to the inference guarantees needed.

## H.6 Check the logic with minimal competing models

Translate first, then build a small case in which one reading holds and another fails. This detects accidental assumptions about quantifiers, roles, or closed-world truth before a larger application amplifies them.

## Worked check

**Question.** Two readers each borrowed a different book, and neither borrowed the other book. Does “everyone borrowed a book” entail “someone lent one common book to everyone” in this model?

**Answer.** No. The first permits one witness per reader; the second requires a single shared item and also introduces a lending relation not supplied by the original claim.
