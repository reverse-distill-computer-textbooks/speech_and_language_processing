# C · Kneser-Ney Smoothing

[Authors’ web appendix C (August 19, 2026 draft)](https://web.stanford.edu/~jurafsky/slp3/C.pdf)

## C.1 Release probability mass from observed counts

Subtract a fixed discount from each positive count before normalization. Redistribute the recovered mass through a lower-order distribution. The total mass released scales with the number of positive continuation types, not the sum of their raw frequencies.

## C.2 Back off by diversity of contexts

A continuation probability for a word depends on how many different contexts preceded it, not just how many times it occurred. A word frequent in one fixed expression should not dominate when that expression’s preceding token is absent. In interpolation, add the discounted observed probability and the context-dependent lower-order contribution; verify normalization on every context.

## Worked check

**Question.** X follows one distinct context 100 times; Y follows three distinct contexts once each. Which receives more lower-order continuation mass?

**Answer.** Y gets three times X’s continuation mass, even though X has much larger unigram frequency. This comparison concerns the lower-order component only.
