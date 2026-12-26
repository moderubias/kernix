"""Balanced comparisons of the release, intermediate and vectorized paths."""

import json
import random
import time
from measure import run, validate


names = [
    "matmul_32_f64",
    "matmul_batched_4x16x32x16_f32",
    "matmul_batched_4x16x32x16_f64",
    "sparse_matvec_2048_f64",
    "sparse_matmul_512x32_f64",
    "sparse_matmul_512x32_f32",
    "cholesky_rank_update_256_f64",
    "cholesky_rank_downdate_256_f64",
]
rng = random.Random(64)
for i in range(6):
    rng.shuffle(names)
    for name in names:
        builds = ["old", "final", "simd"]
        if i >= 3:
            builds.reverse()
        offset = i % 3
        for version in builds[offset:] + builds[:offset]:
            start = time.time()
            data = json.loads(run("taskset", "-c", "2", "./"+version+"-time", name, "kernix", "time"))
            validate(data)
            print(json.dumps([i, name, "time", version, start, data],
                             allow_nan=False, separators=(",", ":")), flush=True)
