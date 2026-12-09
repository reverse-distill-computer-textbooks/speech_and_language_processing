# Lab: Train deterministic byte-pair merges

## Start from bytes, not display characters

Split each training piece into its UTF-8 bytes. Repeatedly count adjacent token pairs inside pieces, and merge a most frequent pair. When counts tie, choose lexicographically by byte strings, so changing the order of the pieces does not change the model. Encode with the learned rules in order. Overlapping occurrences are counted during rule selection but applied left to right without overlap: the pair a+a in aaaa yields two copies of aa, not three.

![One learned pair merges two disjoint spans in a four-byte input. Concatenating the resulting tokens returns the original bytes.](../images/byte-pair.svg)

## Run it and verify the invariant

- [Python source](../code/python/bpe.py)
- [Rust source](../code/rust/bpe.rs)

Each implementation tests 16,380 UTF-8 round trips over twelve budgets and all strings through length five over a four-character alphabet containing both single-byte and multibyte characters. Fixtures check a tied merge and overlapping occurrences. Some intermediate tokens may contain only part of a Unicode code point. Reassemble the bytes before decoding as text.

## Compare compression and segmentation

Duplicate a training piece and rerun the test. The same input will still round-trip, but its token count can change. This is a byte-preserving instructional tokenizer, not a production model tokenizer: it makes no claims about normalization, whitespace segmentation, reserved tokens, or learned vocabularies from a named model.

See [words and tokens](02.md).
