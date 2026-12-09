"""Best two-tag sequence under small, additive integer scores."""
from itertools import product


def decode(emissions, transition):
    if not emissions:
        return 0, []
    costs = list(emissions[0])
    parents = []
    for e in emissions[1:]:
        prev = [max(range(2), key=lambda k: costs[k]+transition[k][t]) for t in range(2)]
        costs = [e[t]+costs[prev[t]]+transition[prev[t]][t] for t in range(2)]
        parents.append(prev)
    end = max(range(2), key=costs.__getitem__)
    path = [end]
    for p in reversed(parents):
        path.append(p[path[-1]])
    return costs[end], path[::-1]


def score(path, emissions, tr):
    return (sum(row[t] for row,t in zip(emissions,path))
            +sum(tr[a][b] for a,b in zip(path,path[1:])))


def main():
    trials = 0
    for n in range(7):
        for tokens in product(range(2),repeat=n):
            for bias in range(-6,7):
                emissions = [(bias,2) if x else (3,-bias) for x in tokens]
                for tr in (((0,1),(2,0)),((3,-4),(-4,3)),((0,0),(0,0))):
                    best,path = decode(emissions,tr)
                    assert len(path)==n and score(path,emissions,tr)==best
                    assert best==max(score(p,emissions,tr) for p in product(range(2),repeat=n))
                    trials += 1
    print(f"{trials} best-path results agree with exhaustive enumeration")


if __name__ == "__main__":
    main()
