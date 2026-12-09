# G · Combinatory Categorial Grammar

[Authors’ web appendix G](https://web.stanford.edu/~jurafsky/slp3/G.pdf)

## G.1 Look up what a phrase still needs

A CCG category names a result and the category and side of the argument it takes. For instance S\\NP takes a noun phrase from the left to make a sentence. Read parentheses before slashes: they identify which argument is consumed next.

## G.2 Put constituent behavior in lexical entries

A transitive verb such as “trusts” can have category (S\\NP)/NP: take the object on the right, then the subject on the left. The lexicon can list different categories for different uses of one form, making lexical selection central to parsing.

## G.3 Build larger categories by a small calculus

Application consumes an adjacent argument; composition chains compatible functions; type raising treats an argument as a function over a larger functor. Composition helps derive some coordination and long-distance relations without a separate special rule for each surface pattern.

## G.4 Derive a categorial treebank with declared conventions

CCGbank converts syntactic annotation into categorial derivations. Use its categories and held-out splits to evaluate a parser, but remember that conversion choices determine what is measured. Compare category accuracy with dependency accuracy: they answer different questions.

## G.5 Separate wrong readings from alternate derivations

Different lexical categories can yield different interpretations, while distinct rule sequences can yield equivalent dependencies or meanings. Control the latter with a normal-form convention so a chart does not waste work distinguishing derivations you intend to treat as equivalent.

## G.6 Combine lexical scores with a global derivation

Predict candidates for each position and combine them with grammar rules in a chart. A locally less likely category can be necessary for a legal high-scoring full sentence, so retaining a narrow candidate list trades speed against the chance of pruning the answer.

### G.6.1 Predict syntactic categories before composition

A supertagger uses surrounding tokens to assign scores to a rich category inventory. Keeping only the top tag is inexpensive but brittle. Permit additional tags when high-confidence first-pass search yields no full derivation.

### G.6.2 Prioritize estimates of complete derivations

A* can order partial parses by accrued cost plus an optimistic bound on remaining cost. In the usual minimization convention the heuristic should not overestimate; search policy and score decomposition must support any claim that the first complete parse is optimal.

### G.6.3 Relax grammar constraints for a lower bound

With independent lexical costs, sum the cheapest category cost at each uncovered position. Ignoring compatibility makes this no more expensive than any actual completion under that scoring assumption. It may be weak, but it is cheap to precompute.

### G.6.4 Watch a global constraint rescue a lower-ranked tag

If a preferred tag needs an argument to the right but the phrase ends, retain an alternate category that can combine with the available left neighbor. A useful trace logs category, span, inside score, and bound, not just the final tree.

## G.7 Distinguish tag, rule, and search failures

When parsing fails, check whether the required category survived supertagging, whether the rules license the desired combination, and whether search retained the item. More search cannot recover a forbidden derivation.

## Worked check

**Question.** Give a simple CCG derivation for “Kai trusts Jo,” using NP for both names.

**Answer.** Trusts as (S\\NP)/NP first applies to Jo on its right, yielding S\\NP; this applies to Kai on its left, yielding S.
