#!/usr/bin/env python3

## Reference graph generator
# This script is intended to be run exactly once to establish reference graphs.
# However, we may want to add graphs later on, if new experiments require them.
# Hence, this notebook will never overwrite existing graphs, and only add new ones.
# If you need to add additional graphs, please do so at the end of the script by adding (but never removing!)
# store_graph lines


import networkit as nk
from pathlib import Path
import powerlaw


def regular_graph(n, r):
    assert 0 <= r < n
    assert (r % 2 == 0) or (n % 2 == 0)

    return (
        f"reg_n{n:05}_deg{r}",
        nk.generators.HavelHakimiGenerator(
            [r] * n, ignoreIfRealizable=False
        ).generate(),
    )


def powerlaw_graph(n, ple=3.0, mindeg=1, maxdeg=None):
    key = f"pwl_n{n:05}_ple{ple:1.1f}_mindeg{mindeg}"

    if maxdeg is None:
        maxdeg = min(mindeg * n ** (1 / (ple - 1)), n - 1)
    else:
        key += f"_maxdeg{maxdeg}"

    assert ple > 1
    assert n > 1
    assert 1 <= mindeg < n
    assert mindeg <= maxdeg < n

    while True:
        best_err = float("inf")
        best_seq = None
        best_alpha = None

        for _ in range(100):
            ds_gen = nk.generators.PowerlawDegreeSequence(mindeg, maxdeg, -ple)
            ds_gen.run()
            deg_seq = sorted(ds_gen.getDegreeSequence(n), reverse=True)

            try:
                fit = powerlaw.Fit(deg_seq, xmin=mindeg, discrete=True, verbose=False)
            except Exception:
                # skip this sequence if fitting fails
                continue

            alpha = float(fit.power_law.alpha)
            err = abs(alpha - ple)
            if err < best_err:
                best_err = err
                best_seq = deg_seq
                best_alpha = alpha

        if best_seq is None:
            continue

        graph_gen = nk.generators.HavelHakimiGenerator(
            best_seq, ignoreIfRealizable=False
        )

        try:
            return (key, graph_gen.generate())
        except Exception:
            continue


def store_graph(key, graph, i):
    path = Path(key + i + ".edgelist")
    if path.exists():
        print(f"Skip {key} as file already exists")
        return

    # thoroughly randomize the graph
    es = nk.randomization.EdgeSwitching(graph, 10000)
    es.run()
    graph = es.getGraph()

    nk.writeGraph(graph, str(path), nk.Format.EdgeListSpaceZero)


# i = 0
n_sizes = [100, 1000, 2000, 3000, 4000, 5000, 6000, 7000, 8000, 9000, 10000, 12500, 15000, 17500, 20000, 25000, 30000, 40000, 50000, 60000, 70000, 80000, 90000, 100000]
for size in n_sizes:
    store_graph(*powerlaw_graph(n=size, ple=2.1, mindeg=1), f"_{size}")

# while i < 1000:
#     store_graph(*powerlaw_graph(n=1000, ple=2.1, mindeg=1), f"_{i}")
#     i += 1
# store_graph(*regular_graph(n=100, r=2))
