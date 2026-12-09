# Lab: Decode a best tag path

## Why choose labels jointly?

Each token has a score for each of two possible labels. Add a second score for each adjacent label pair. Local winners can conflict with the favored transitions. For example, local scores [3,0] and [0,2] favor labels 0 then 1. With a transition penalty of 4 for switching and zero for staying, that sequence scores 1, while staying at 0 scores 3.

## Store a predecessor for each state

For each position and current label, add its emission score to the best predecessor score plus the transition. Only the best score ending at the predecessor label matters because future costs use that label, not the earlier path. Record which predecessor gave the best result. After selecting a final label, follow those pointers backward.

- [Python source](../code/python/viterbi.py)
- [Rust source](../code/rust/viterbi.rs)

## Check against every short alternative

Each implementation checks 4,953 combinations of observed bit patterns, score biases, and transition matrices. A separate oracle enumerates all possible labels for each input, including the empty input. More than one path can attain the maximum: the check uses exact total score and evaluates the returned path independently. The additive integer scores are small teaching fixtures, not estimated probabilities.

See [sequence labeling](18.md) and the [hidden-state appendix](appendix-a.md).
