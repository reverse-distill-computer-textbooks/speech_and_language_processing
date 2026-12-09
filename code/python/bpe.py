"""Small byte-pair tokenizer that never merges across pieces."""
from collections import Counter
from itertools import product


def merge(row, pair):
    out, i = [], 0
    while i < len(row):
        if i+1 < len(row) and (row[i], row[i+1]) == pair:
            out.append(row[i] + row[i+1])
            i += 2
        else:
            out.append(row[i])
            i += 1
    return out


def bytes_as_tokens(s):
    return [bytes([b]) for b in s.encode("utf-8")]


def train(pieces, budget):
    rows = [bytes_as_tokens(s) for s in pieces]
    rules = []
    for _ in range(budget):
        counts = Counter(pair for row in rows for pair in zip(row,row[1:]))
        if not counts:
            break
        pair = min(counts, key=lambda p: (-counts[p], p))
        rules.append(pair)
        rows = [merge(r,pair) for r in rows]
    return rules


def encode(text, rules):
    row = bytes_as_tokens(text)
    for rule in rules:
        row = merge(row, rule)
    return row


def main():
    assert train(["aaaa"], 1) == [(b"a", b"a")]
    assert encode("aaaa", train(["aaaa"], 1)) == [b"aa", b"aa"]
    assert train(["ab", "ba"], 1) == [(b"a", b"b")]
    tested = 0
    corpus = ["papaya","papaya","paper","tape","café","茶"]
    for budget in range(12):
        rules = train(corpus,budget)
        assert rules == train(corpus[::-1],budget)
        cases = ["".join(w) for n in range(6)
                 for w in product(("a","p","é","茶"), repeat=n)]
        for text in cases:
            tokens = encode(text,rules)
            assert b"".join(tokens) == text.encode()
            assert len(tokens) <= len(text.encode())
            tested += 1
    print(f"{tested} UTF-8 round trips across merge budgets, plus ties and overlaps")


if __name__ == "__main__":
    main()
