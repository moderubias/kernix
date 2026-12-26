"""Exploratory follow-up for the two intervals above one and a noisy graph case."""

import json
import time

from measure import run, validate


for i in range(12):
    for name in ("matmul_256_f64", "softmax_256x64_f64",
                 "training_backward_2x4x8x4_f64"):
        for version in (["old", "final"] if i % 2 == 0 else ["final", "old"]):
            start = time.time()
            data = json.loads(run("taskset", "-c", "2", f"./{version}-time", name, "kernix", "time"))
            validate(data)
            print(json.dumps([i, name, "time", version, start, data],
                             allow_nan=False, separators=(",", ":")), flush=True)
