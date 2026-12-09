# A · Hidden Markov Models

[Authors’ web appendix A (August 19, 2026 draft)](https://web.stanford.edu/~jurafsky/slp3/A.pdf)

## A.1 Transitions describe local dynamics

A first-order chain conditions the next state on the current state, not the whole path. Multiply the initial-state probability and the successive transition probabilities to score a complete path. Begin by checking that each outgoing row has total mass one.

## A.2 Separate hidden causes and visible evidence

An HMM attaches an emission distribution to each hidden state and assumes the observation depends on that state given the hidden path. This is useful when observable symbols give indirect clues about labels, but a persistent unmodeled influence can violate the independence assumptions.

## A.3 Sum path mass without enumerating paths

The forward recurrence first sums all predecessor scores weighted by their transitions, then multiplies by the new emission. Each cell represents the joint probability of the prefix and the final state. Summing the final row yields sequence likelihood; use scaling or log-sum-exp to prevent numerical underflow.

## A.4 Keep the best path and its predecessor

Viterbi uses a maximum rather than a sum and records a backpointer per time and state. Trace those pointers from the best endpoint. Selecting the most probable state independently at each time is a different operation and can create a path forbidden by the transitions.

## A.5 Learn from soft alignments

Backward messages carry likelihood of the suffix conditioned on the current state. Combine them with forward messages to estimate expected transition and emission counts, then renormalize rows in the M-step. This EM procedure can reach a local optimum, so evaluate held-out likelihood and compare initializations.

## A.6 Choose the recurrence by its question

Use forward for evidence, Viterbi for a single legal path, and forward–backward for posterior statistics or training. Cross-check implementations on a two-state model by computing every short path explicitly.

## Worked check

**Question.** For two competing complete paths with joint probabilities 0.12 and 0.08, what are the likelihood and Viterbi score?

**Answer.** The observation likelihood is 0.20, while the best path has joint score 0.12. Its posterior given the observation is 0.60, not 0.12.
