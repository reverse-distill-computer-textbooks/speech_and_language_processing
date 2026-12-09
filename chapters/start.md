# How to use this guide

Three questions recur across the draft: what representation does the model see, what decision does it make, and what evidence says that the decision helped? Keep them separate. An accuracy change might reflect a different representation, different evaluation data, or simply a different way of counting results.

## Follow the representation

Start with [words and tokens](02.md), then compare [count-based models](03.md), [embeddings](05.md), and [transformers](07.md). Use the [byte-pair lab](lab-bpe.md) to see why token counts depend on the training corpus and merge budget without changing the bytes.

## Follow the decision

Compare [retrieval and generation](11.md), [translation](13.md), and [recognition](16.md). Then look at [sequence labeling](18.md) and [structured parsing](19.md): the decision can be a whole sequence or tree rather than an independent class per token. Run the [best-tag-path lab](lab-viterbi.md) for an example where local label choices need not maximize the joint score.

## Keep the edition straight

The [authors' August 2026 draft page](https://web.stanford.edu/~jurafsky/slp3/) identifies the release. [Interpretability](10.md) is partial; [Agents](12.md) is an unwritten placeholder. Later drafts may add topics or renumber chapters. The appendix links point to separately released supplements.
