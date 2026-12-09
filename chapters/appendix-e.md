# E · Statistical Constituency Parsing

[Authors’ web appendix E (August 19, 2026 draft)](https://web.stanford.edu/~jurafsky/slp3/E.pdf)

## E.1 Attach probabilities to grammar choices

Normalize probabilities across productions with the same left side. A complete parse’s weight is the product of local production probabilities. This supplies a ranking for competing parses without requiring them to have different yields.

### E.1.1 Choose among trees for one sentence

Compare the joint tree-and-yield weights across competing parses of a fixed sentence. If the posterior probability of a parse is needed, normalize across all parses of that sentence, not across the few proposals a heuristic returned.

### E.1.2 Sum all trees to score a string

A string’s language-model probability sums the weights of its derivations. An inside recurrence computes that mass without listing each tree; the best derivation alone is only a lower bound on it.

## E.2 Retain weighted span items

Probabilistic CKY combines compatible children over each split and multiplies their weights by the rule’s probability. Keep the best score and backpointer for decoding, or sum alternatives for inside likelihood. In log space these become addition with max or log-sum-exp.

## E.3 Learn rule statistics at the available supervision level

Annotated trees give direct production counts conditioned on the left-side category. Without trees, inside–outside can estimate expected production counts and iteratively refit parameters. The latter is more sensitive to initialization and model assumptions.

## E.4 Recognize the factorization’s limits

A category-only expansion model is easy to estimate but discards information about its syntactic environment and the words being combined. Diagnose mismatches with particular constructions instead of just adding many rules indiscriminately.

### E.4.1 Restore useful context dependencies

An NP in a subject position may behave differently from an NP inside a prepositional phrase. Marking a category’s parent can make these distributions distinct, at the cost of sparser training counts.

### E.4.2 Retain word-level preferences

Attachment can hinge on which noun or verb governs a phrase. An unlexicalized rule assigns the same local preference even if the governing words differ, hiding collocations and selection preferences.

## E.5 Split nonterminals where the data justify it

Refine coarse symbols into observable or learned subcategories, then refit rule probabilities. Splitting adds discrimination but can fragment rare events, so compare selected subsets and consider merging weak splits.

## E.6 Carry heads through grammar productions

Lexicalized models annotate constituents with a head word and organize some probabilities around relations among heads. This helps attachment but creates large parameter spaces. Use smoothing, structural factorization and pruning rather than treating every full lexicalized rule as a common event.

### E.6.1 Generate dependents around a designated head

A Collins-style approach predicts a head and models modifiers around it under a factored rule distribution. Start and stop decisions allow varying numbers of modifiers. Compare with a small unlexicalized baseline to isolate which errors improved.

## E.7 Separate the grammar from the decoder

The model chooses what evidence influences a tree’s score; the chart chooses how to compute scores efficiently. A more exact decoder cannot fix a model that assigns the highest weight to the wrong parse.

## Worked check

**Question.** Two parses of one sentence weigh 0.018 and 0.012, and there are no others. What are the best weight, string probability, and best tree posterior?

**Answer.** 0.018, 0.030, and 0.6 respectively.
