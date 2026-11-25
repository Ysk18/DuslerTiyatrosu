"""Surprise's algorithms on the folds written by `quality_check` (section D).

Measurement only, for docs/recommender-design-choices.md ("Compared with published results"):
the same 5 folds of MovieLens 100k, the same machine, so RMSE, MAE and times can be put next
to the engine's. Default parameters, as in Surprise's own benchmark.

    cargo run --release -p recommender --example quality_check   # writes the folds
    python -m venv .venv && .venv/bin/pip install scikit-surprise
    .venv/bin/python crates/recommender/examples/surprise_compare.py target/movielens/ml-100k/folds

Optional second argument: comma-separated algorithm names to run (default: all).
"""

import sys
import time

from surprise import (
    SVD,
    SVDpp,
    BaselineOnly,
    Dataset,
    KNNBaseline,
    NMF,
    Reader,
    SlopeOne,
    accuracy,
)
from surprise.model_selection import PredefinedKFold

ALGORITHMS = {
    "BaselineOnly": lambda: BaselineOnly(verbose=False),
    "SVD": lambda: SVD(random_state=0),
    "SVD++": lambda: SVDpp(random_state=0),
    "KNNBaseline": lambda: KNNBaseline(verbose=False),
    "NMF": lambda: NMF(random_state=0),
    "SlopeOne": lambda: SlopeOne(),
}


def main() -> None:
    folds_dir = sys.argv[1]
    names = sys.argv[2].split(",") if len(sys.argv) > 2 else list(ALGORITHMS)
    reader = Reader(line_format="user item rating timestamp", sep="\t", rating_scale=(1, 5))
    files = [(f"{folds_dir}/u{i}.base", f"{folds_dir}/u{i}.test") for i in range(1, 6)]
    data = Dataset.load_from_folds(files, reader=reader)
    folds = list(PredefinedKFold().split(data))

    print("   method                 |  RMSE |  MAE  | fit (s) | test (s), means over the folds")
    for name in names:
        rmse = mae = fit_s = test_s = 0.0
        for train, test in folds:
            algorithm = ALGORITHMS[name]()
            started = time.perf_counter()
            algorithm.fit(train)
            fit_s += time.perf_counter() - started
            started = time.perf_counter()
            predictions = algorithm.test(test)
            test_s += time.perf_counter() - started
            rmse += accuracy.rmse(predictions, verbose=False)
            mae += accuracy.mae(predictions, verbose=False)
        n = len(folds)
        print(
            f"   {name:<22} | {rmse / n:.3f} | {mae / n:.3f} | {fit_s / n:7.2f} | {test_s / n:7.2f}",
            flush=True,
        )


if __name__ == "__main__":
    main()
