# D · Spelling Correction and the Noisy Channel

[Authors’ web appendix D (August 19, 2026 draft)](https://web.stanford.edu/~jurafsky/slp3/D.pdf)

## D.1 Rank intended forms by plausibility and error likelihood

Score each candidate by its language prior multiplied by the likelihood of observing the typed form if that candidate was intended. Generate a small candidate set first and learn or smooth error rates; a low edit distance alone is not enough.

## D.2 Score real words in context

A typo can produce a valid vocabulary entry, so a dictionary check alone misses it. Include the unchanged token as a candidate and compare full context scores and error priors before changing real words unnecessarily.

## D.3 Model more than one isolated character slip

Common errors can involve several characters, depend on neighbors, or reflect how the intended term sounds. Evaluate suspicious substitutions alongside unchanged text and report false correction rate; preserving names or domain words can matter more than recovering marginal edits.

### D.3.1 Use variable-length alignments and sound cues

An error model can align source and observed spans of different lengths instead of counting all changes independently. A pronunciation-based channel supplies alternatives for phonetically plausible confusions. Combine evidence carefully so the same alignment is not overcounted.

## Worked check

**Question.** Candidate A has prior 0.02 and error likelihood 0.3, while B has prior 0.05 and likelihood 0.08. Which wins?

**Answer.** A: 0.006, greater than B’s 0.004. The more probable candidate in the language alone need not have the better posterior score.
