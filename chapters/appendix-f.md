# F · Constituency Grammars

[Authors’ web appendix F (August 19, 2026 draft)](https://web.stanford.edu/~jurafsky/slp3/F.pdf)

## F.1 Test a span as a syntactic unit

A constituent is a sequence of words that behaves as a unit in structure. Substitution and coordination can give evidence, but no single test works in every context. Represent ambiguities as multiple plausible structures rather than selecting a word boundary by intuition.

## F.2 Express nesting with reusable productions

Rewrite a category as a sequence of categories or words without inspecting neighbors outside that category. This captures recursive phrases with finitely many rules and explains why a string can have more than one tree.

### F.2.1 Specify exactly what the grammar accepts

Define nonterminals, terminals, productions and a start symbol. An accepted string is a terminal yield derivable from the start. A grammar may generate a sentence that is pragmatically strange; syntactic licensing and plausibility are different tests.

## F.3 Map category rules to recurring constructions

Start with compact phrase patterns and test positive and negative examples. Rules that generate all desired examples but many impossible ones need a constraint or a narrower category.

### F.3.1 Model sentence-level phrase order

A subject–predicate rule captures many declarations but not all questions or commands. Add alternatives intentionally rather than allowing arbitrary constituent order.

### F.3.2 Use recursion for embedded material

A clause can occur inside a sentence or another phrase. Embed it at a recognized complement or modifier position; allowing clauses everywhere makes the grammar too permissive.

### F.3.3 Distinguish NP core and modifiers

A noun phrase may contain a determiner, adjectives, a head noun and postmodifiers. “Small baskets with lids” illustrates a postmodifying phrase; adding attachment alternatives can create ambiguity.

### F.3.4 Constrain complements by predicate type

An intransitive verb can stand without an NP complement, while a transitive use may require one. A grammar listing both shapes but ignoring the verb’s lexical class makes the wrong predictions.

### F.3.5 Coordinate comparable structures

A conjunction can link categories at different structural levels. Permit NP+NP and VP+VP, for example, without collapsing them to a flat sequence. Track the resulting scope ambiguity when conjunction and modifiers interact.

## F.4 Treat labeled trees as data with conventions

Treebanks turn linguistic analysis into examples that parsers can learn from and be evaluated on. Inspect treebank guidelines before deciding whether a “wrong” predicted structure is linguistically invalid or just incompatible with the annotation scheme.

### F.4.1 Use a documented annotation scheme

The Penn Treebank supplies phrase-level labels and tree structures at corpus scale. Its genre and annotation policies influence what a model learns, so evaluation on other domains remains important.

### F.4.2 Extract rules and notice coverage gaps

Convert each annotated parent and child sequence into a grammar production, then count or share patterns. An extracted grammar documents observed structures but can miss productive rare constructions and overfit idiosyncrasies.

### F.4.3 Choose the head by language-specific conventions

A head word often anchors a constituent’s category and distribution. Use explicit rules to choose among possible children consistently; alternatives on coordination or function words change downstream dependencies.

## F.5 Transform rules while tracking what is preserved

A binary normal form makes span parsing simpler by replacing long right sides with sequences of binary productions and treating lexical, unary and empty productions appropriately. Equivalent languages may still have different trees, so preserve back-mapping if the original annotation matters.

## F.6 Use a CFG as a structural model, not a full meaning model

It supplies a compact space of candidate trees. To prefer one ambiguous analysis, add evidence such as a probabilistic ranking model; to express agreement, use features or carefully refined categories.

## Worked check

**Question.** Given NP → Det Adj N, how could you binarize without licensing a new terminal yield?

**Answer.** Introduce a fresh symbol X unique to that grouping, then use NP → Det X and X → Adj N. Flatten X when recovering the original tree.
