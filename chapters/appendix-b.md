# B · Naive Bayes, Text Classification, and Sentiment

[Authors’ web appendix B (August 19, 2026 draft)](https://web.stanford.edu/~jurafsky/slp3/B.pdf)

## B.1 Rank classes by prior and token evidence

For each class, add its log prior to the sum of log token probabilities under that class. The conditional-independence simplification makes inference cheap, but correlated tokens can make the resulting confidence too extreme.

## B.2 Estimate distributions with unseen words in mind

Count tokens per labeled class and smooth each class’s vocabulary distribution. Use document counts, not token counts, for class priors. Keep vocabulary fitting inside training; decide consistently whether an unseen token is ignored or mapped to a trained unknown type.

## B.3 Trace a classification by odds

Divide the likelihood under one class by its counterpart under the other and multiply by prior odds. A word equally common under each adds no odds evidence. Repeat counts raise each likelihood ratio to a power, which is useful or harmful depending on whether repetitions are meaningful.

## B.4 Capture sentiment beyond raw repetition

Binarized inputs can prevent a repeated adjective from overpowering other evidence. Negation marking can distinguish “useful” from “not useful,” while punctuation and informal spellings may carry signal. Compare these feature choices on held-out in-domain text.

## B.5 Align text features with the application

Topic classification can benefit from recurring topical terms, while spam filtering faces changing distributions and unequal cost for false blocks and missed spam. Inspect errors by document type and tune threshold rather than assuming the default argmax suits every deployment.

## B.6 Read each class model as a unigram generator

A multinomial model explains a document as repeated independent draws from a class-specific token distribution. This explains its efficient scoring and its blindness to order. A high probability for a word sequence need not imply it is grammatical.

## B.7 Separate reliability from coverage

Precision conditions on positive predictions; recall conditions on positive truth. F1 is their harmonic mean. State what “positive” means and how you handle a zero denominator before comparing systems.

### B.7.1 Aggregate across labels deliberately

Micro-score pools the underlying decision counts, emphasizing common classes. Macro-score gives each class a vote, exposing neglected rare classes. Publish per-label counts so either average can be interpreted.

## B.8 Resample without mixing dependent rows

Cross-validation rotates held-out folds and is useful for small samples. Keep posts by the same author, duplicates, or related records in the same fold when independence otherwise breaks. Keep a separate untouched test set for a final estimate.

## B.9 Quantify variability, not just the score lead

Two runs can differ by chance on a finite test set. Define the statistic and unit of sampling beforehand. Evaluate paired systems on the same examples and report both effect size and uncertainty.

### B.9.1 Resample matched predictions together

Draw test examples with replacement and apply the same sampled indices to each system. Recompute the score difference for each draw. This preserves sample-level dependence; use meaningful groups when examples are clustered.

## B.10 Look for real effects of mistaken labels

Define who bears the cost when a class is over- or under-predicted. Audit slices for disparities, check whether labels represent a defensible construct, and offer review when errors are consequential. High averaged accuracy alone does not establish safety or fairness.

## B.11 Use a strong cheap baseline before overengineering

A well-specified tokenizer, honest split and smoothed model give a fast reproducible baseline. If it fails, inspect token coverage, data leakage and thresholds before blaming model capacity.

## Worked check

**Question.** Two classes have equal priors. A token has probabilities 0.3 in A and 0.1 in B. With two occurrences and no other tokens, what are posterior odds for A?

**Answer.** Under the multinomial assumptions the odds are 3²=9 to 1. A presence-only model would not count the repeat as an additional independent draw.
