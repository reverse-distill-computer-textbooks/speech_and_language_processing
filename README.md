# Speech and Language Processing

Original study notes for Daniel Jurafsky and James H. Martin's *Speech and Language Processing*, keyed to the **third-edition draft of August 19, 2026**. See the [authors' release page](https://web.stanford.edu/~jurafsky/slp3/) and [pinned manuscript source](https://web.stanford.edu/~jurafsky/slp3/ed3book.pdf). The full PDF used to verify the outline has SHA-256 `88d0362c3bcb62a0cd09403fb80fd15e778dd53566943912ab1047cda3ff5c79`. No source PDFs, figures, exercises, or solutions are copied here.

The reader follows the numbered manuscript slots and their PDF bookmark order. Numbers on companion section headings are local navigation indices, not necessarily the numbers printed in the manuscript. Chapter 10 is partial, and Chapter 12 is an unwritten placeholder in this release. The companion marks both rather than inventing manuscript content. Appendices A–K are the authors' separate web supplements, not part of the bound draft PDF.

## Read locally

```sh
python3 -m http.server 8000 --bind 127.0.0.1
```

Open <http://127.0.0.1:8000/> to browse chapters, search across the notes, and preview Python and Rust with syntax highlighting. The reader loads pinned CDN libraries. Start with the [reading map](chapters/start.md).

## Run the examples

```sh
for lab in bpe viterbi; do
  python3 "code/python/$lab.py" || exit 1
  rustc --edition=2021 -D warnings -O "code/rust/$lab.rs" -o "/tmp/slp-$lab" || exit 1
  "/tmp/slp-$lab" || exit 1
done
```

- [Train deterministic byte-pair merges](chapters/lab-bpe.md) with a tiny original corpus and exact UTF-8 round trips.
- [Decode a best tag path](chapters/lab-viterbi.md) and compare the dynamic program to exhaustive sequence enumeration.

The [MIT license](LICENSE) applies to original material in this repository only.
