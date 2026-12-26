"""Paired CPU measurements. Run in a directory with workloads.txt, base/,
candidate/ (committed trees including lockfiles), and four binaries.
Build benchmarks/harness with --release --locked (time) and separately with
--features allocation-counting (resources). Prefix binaries old- or final-.
"""
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import random
import subprocess
import time

def run(*cmd):
    return subprocess.check_output(cmd, text=True).strip()

def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def validate(value):
    if isinstance(value, float) and not math.isfinite(value):
        raise ValueError("nonfinite measurement")
    if isinstance(value, dict):
        for x in value.values():
            validate(x)
    if isinstance(value, list):
        for x in value:
            validate(x)

def main():
    names = Path('workloads.txt').read_text().splitlines()
    modes = ['time', 'resources']
    versions = ['old', 'final']
    metadata = dict(
        cpu=run('lscpu'), os=platform.platform(), rust=run('rustc','-Vv'),
        cargo=run('cargo','-V'), clock='ns', started=time.time(),
        flags=os.getenv('RUSTFLAGS',''), load=os.getloadavg(),
        hashes={v+'-'+m:digest(v+'-'+m) for v in versions for m in modes},
        locks={p:digest(p) for d in ['base','candidate']
               for p in (d+'/Cargo.lock',d+'/benchmarks/harness/Cargo.lock')},
        affinity='4 or 4,5 for parallel', seed=1301,
    )
    Path('final-meta.json').write_text(json.dumps(metadata,indent=2)+'\n')
    rng = random.Random(metadata['seed'])
    extra = {n for n in names if n.startswith(('solve_', 'sparse_', 'tensordot_', 'cholesky_rank_',
              'matmul_32_', 'matmul_batched_', 'matmul_sum_backward_'))}
    for i in range(9):
        order = names.copy() if i < 5 else sorted(extra)
        rng.shuffle(order)
        for name in order:
            cpu = '4,5' if name.startswith('parallel_') else '4'
            for mode in modes if i == 0 else ['time']:
                for v in versions[::1 if (i+names.index(name))%2==0 else -1]:
                    start = time.time()
                    data = json.loads(run('taskset','-c',cpu,'./'+v+'-'+mode,name,'kernix',mode))
                    validate(data)
                    if mode == 'time':
                        if len(data['per_call']['samples_ns']) != 256 or data['per_call']['p50_ns'] <= 0:
                            raise ValueError(name)
                    print(json.dumps([i,name,mode,v,start,data],allow_nan=False,
                                     separators=(',',':')),flush=True)

if __name__ == '__main__':
    main()
