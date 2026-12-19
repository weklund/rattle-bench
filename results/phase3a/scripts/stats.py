"""Shared summary statistics for Phase 3A benches."""

from __future__ import annotations

import math
import random
import statistics


def percentile(sorted_vals: list[float], p: float) -> float:
    if not sorted_vals:
        raise ValueError("empty")
    if len(sorted_vals) == 1:
        return sorted_vals[0]
    k = (len(sorted_vals) - 1) * (p / 100.0)
    lo = int(k)
    hi = min(lo + 1, len(sorted_vals) - 1)
    frac = k - lo
    return sorted_vals[lo] * (1.0 - frac) + sorted_vals[hi] * frac


def summarize(values: list[float]) -> dict:
    ordered = sorted(values)
    q1 = percentile(ordered, 25)
    q3 = percentile(ordered, 75)
    median = statistics.median(values)
    deviations = [abs(v - median) for v in values]
    return {
        "n": len(values),
        "samples": values,
        "median": median,
        "p95": percentile(ordered, 95),
        "p99": percentile(ordered, 99),
        "iqr": q3 - q1,
        "min": min(values),
        "max": max(values),
        "mad": statistics.median(deviations),
        "mean": statistics.mean(values),
        "variance": statistics.variance(values) if len(values) > 1 else 0.0,
        "stdev": statistics.stdev(values) if len(values) > 1 else 0.0,
    }


def geomean(values: list[float]) -> float:
    if not values or any(v <= 0 for v in values):
        raise ValueError("geomean needs positive values")
    return math.exp(sum(math.log(v) for v in values) / len(values))


def bootstrap_ratio_ci(
    numer: list[float],
    denom: list[float],
    seed: int = 20261219,
    resamples: int = 10000,
) -> dict:
    """Bootstrap 95% interval of median(numer)/median(denom)."""
    rng = random.Random(seed)
    ratios = []
    n_n = len(numer)
    n_d = len(denom)
    for _ in range(resamples):
        ns = [numer[rng.randrange(n_n)] for _ in range(n_n)]
        ds = [denom[rng.randrange(n_d)] for _ in range(n_d)]
        ratios.append(statistics.median(ns) / statistics.median(ds))
    ratios.sort()
    return {
        "median_ratio": statistics.median(numer) / statistics.median(denom),
        "ci95_low": percentile(ratios, 2.5),
        "ci95_high": percentile(ratios, 97.5),
        "seed": seed,
        "resamples": resamples,
    }
