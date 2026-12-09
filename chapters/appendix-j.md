# J · Pointwise Mutual Information (PMI)

[Authors’ web appendix J](https://web.stanford.edu/~jurafsky/slp3/J.pdf)

## Define a pair sample space

Select a window policy and count target–context **pairs**, then compute joint and marginal proportions over that same collection of pairs. Mixing document counts with pair marginals makes the independence comparison invalid.

## Measure lift and clip negative weights

PMI is log₂ of the observed pair probability divided by its independent expectation. A positive value is evidence of greater-than-expected association, not a direction of causation. PPMI floors negative values at zero, yielding a convenient nonnegative sparse representation.

## Control the noise of rare contexts

One coincidence between extremely rare words can have high PMI despite weak evidence. Low-count filters, count smoothing, or a context distribution smoothed by exponentiation can temper unstable rankings. Report the averaging and count conventions so others can reproduce a matrix.

## Worked check

**Question.** In 100 pairs, the target occurs 10 times and the context occurs 20 times. They occur together 4 times. What is PMI?

**Answer.** Independence predicts 2 pairs. The ratio is 2 and log₂(2)=1 bit, so PPMI is also 1.
