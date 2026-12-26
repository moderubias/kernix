"""Exploratory retest of outliers and small kernels on a second logical CPU."""

import json
import random
import time

from measure import run, validate


NAMES = [
    "matmul_32_f64",
    "matmul_batched_4x16x32x16_f32",
    "matmul_batched_4x16x32x16_f64",
    "matmul_256_f64",
    "min_norm_32x64_rank32_f64",
    "min_norm_64x32_rank16_f64",
    "pivoted_qr_256x64_f64",
    "sparse_matvec_2048_f64",
    "sparse_matmul_512x32_f64",
    "training_record_2x4x8x4_f64",
    "training_shared_backward_64x32_f64",
]


def main():
    rng = random.Random(32)
    for i in range(12):
        names = NAMES.copy()
        rng.shuffle(names)
        for name in names:
            builds = ["old", "new", "final"]  # new is the pilot
            if (i // 3) % 2:
                builds.reverse()
            offset = i % 3
            for version in builds[offset:] + builds[:offset]:
                start = time.time()
                raw = run("taskset", "-c", "2", "./" + version + "-time", name, "kernix", "time")
                result = json.loads(raw)
                validate(result)
                print(json.dumps([i, name, "time", version, start, result],
                                 allow_nan=False, separators=(",", ":")), flush=True)


if __name__ == "__main__":
    main()
