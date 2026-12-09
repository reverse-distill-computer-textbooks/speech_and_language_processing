# K · Frame-Based Dialogue Systems

[Authors’ web appendix K](https://web.stanford.edu/~jurafsky/slp3/K.pdf)

### K.0.1 Track the pieces needed to complete a request

A frame defines slots and acceptable values for a task; a dialogue populates them from present and earlier turns. Ask only for missing information relevant to the task, and let users change previously recorded choices.

### K.0.2 Evaluate completed tasks as well as model outputs

Slot accuracy is useful but can hide a single wrong field that invalidates the full request. Also measure successful completion, interaction cost, needless confirmations and recovery after corrections. Compare failures across realistic phrasing and dialogue lengths.

## K.1 Keep interpretation, state, action and phrasing distinct

A user statement can signal a correction or request, update part of the task state, and require a new response decision. Modularity makes it possible to see whether an error started in interpretation, memory, policy or response wording.

### K.1.1 Label what an utterance does

A dialogue act distinguishes offering a value from asking for one, confirming, or rejecting a proposal. “Tuesday” can be an answer, a correction or a tentative suggestion depending on nearby turns.

### K.1.2 Update the state without discarding unrelated fields

Track values and uncertainty across turns. An explicit correction should overwrite its target while preserving other valid constraints. Keep unresolved alternatives rather than silently committing when ambiguity would change the action.

### K.1.3 Select the next action by task and uncertainty

The policy can ask, confirm, report, or execute an authorized step. Use confirmation when a wrong value matters more than the cost of another question; high confidence in one field does not transfer to every field.

### K.1.4 Realize an action without changing its meaning

A response generator can template or verbalize the chosen act. Preserve slot values and uncertainty exactly: “requested” and “confirmed” are not interchangeable. Test phrasing against the actual state transitions.

## Worked check

**Question.** The system recorded Tuesday at 3 p.m. The user says “Actually, make that Thursday.” What is the state update?

**Answer.** Set the day to Thursday and retain 3 p.m. if the utterance clearly targets the day; use clarification only if the revised time is genuinely unclear.
