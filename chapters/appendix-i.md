# I · Word Senses and WordNet

[Authors’ web appendix I](https://web.stanford.edu/~jurafsky/slp3/I.pdf)

## I.1 Treat senses as a useful level between words and contexts

One form can realize multiple concepts; a sense inventory organizes those interpretations at a chosen granularity. Start with how distinctions affect the task: product search may need coarse senses, while lexicography can justify finer ones.

### I.1.1 Find evidence that uses deserve separate treatment

Compare paraphrases, syntax, and the other words contexts license. If two groups admit incompatible substitutes, a separate sense may help. Flexible metaphor and systematic extensions can nevertheless blur boundaries.

### I.1.2 Choose a granularity that annotators can use

A dictionary can split definitions more finely than annotators can reliably label. If agreement is poor, report it and consider grouping related senses before attributing all errors to the model.

## I.2 Name the relation, not just closeness

Synonymy, opposition, taxonomic inclusion, and part–whole structure support different inference. A sparrow is a bird; a wing is part of a bird. Conflating the two leads to nonsensical inheritance.

## I.3 Use linked synsets, not flat synonym lists

WordNet groups word senses into synsets and gives them definitions and links. Resolve a written form to its candidate synsets before traversing links; a graph neighborhood inherited from a different sense can misdirect retrieval.

### I.3.1 Track direction and relation type

A word-sense graph can distinguish narrower from broader synsets and express parts or lexical opposition. Test a chosen path by stating each relation in words rather than treating every edge as “similar to.”

## I.4 Disambiguate a token in its specific sentence

Given a target occurrence and its inventory, predict the sense suitable for that context. Frequent senses dominate many datasets, so report both a most-frequent-sense baseline and results for rare senses.

### I.4.1 Design training and testing around sense labels

Use a sense-tagged corpus with clear inventory versions and identified targets. Split to avoid near-duplicate contexts, and distinguish unseen words, unseen senses of known words, and new-domain contexts.

### I.4.2 Compare contextual vectors to labeled evidence

Encode the token with its surrounding text, then compare it to representations built from labeled examples or glosses. Choose pooling for multi-subword targets and check whether contextual similarity merely favors nearby topical words over the intended meaning.

## I.5 Match alternative approaches to missing resources

Hand-built features, lexical definition overlap, binary occurrence comparison and linked corpora all offer useful fallbacks. Evaluate them against the available supervision rather than assuming they answer identical questions.

### I.5.1 Learn from explicit contextual features

Nearby words, collocations, syntactic roles and topical context can feed a classifier. Explicit features aid inspection but may fail when wording or domain changes.

### I.5.2 Use definition overlap as a transparent baseline

A Lesk-style method ranks a sense by overlap between its gloss and context, or related glosses. Sparse exact overlap makes it brittle; normalize morphology and recognize when a tie reveals too little lexical evidence.

### I.5.3 Ask whether two occurrences share a reading

Word-in-context evaluation can pair sentences and label same versus different sense without requiring named sense IDs. It helps test context sensitivity but cannot tell you which inventory label to output.

### I.5.4 Exploit linked references with care

A link target can supply noisy evidence about an ambiguous mention’s interpretation. The corpus over-represents link-worthy entities; check alignment with the intended lexical inventory and test away from that selection bias.

## I.6 Incorporate curated lexical relations cautiously

A thesaurus can pull related representations closer or separate contrastive ones. Preserve task-relevant distinctions: taxonomic siblings, synonyms, and antonyms should not all be forced to behave identically.

## I.7 Induce recurring uses without labeled senses

Cluster contextual occurrences to discover plausible readings. Choose the number or granularity of clusters with a validation goal in mind; frequent topics can produce clusters even if the word meaning did not change.

## I.8 Report what the model actually solved

Do not conflate choosing a named sense, pairing readings, or discovering clusters. State which labels and resources were available and compare against a frequency baseline.

## Worked check

**Question.** In “the circuit’s ground pin” and “they planted seeds in the ground,” what distinguishes the readings, and how could a gloss-overlap baseline fail?

**Answer.** The first concerns an electrical reference and the second concerns soil. A gloss using “earth” but no words shared with the target context may receive zero overlap even when its meaning is correct.
