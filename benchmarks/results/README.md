# Historical CPU results

[Current comparison](../README.md) · [All historical reports](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/README.md) · [Download the archive](https://github.com/moderubias/kernix/releases/download/v0.14.0/kernix-benchmarks-through-0.13.1.tar.gz)

The signed `v0.14.0` tree retains all **3,758 files** from this directory, including 77 raw measurement runs, 24 paired studies, the rendered charts and their source snapshots. The archive covers releases through 0.13.1. The small folders left here preserve links from earlier GitHub Releases.

| Version | Measurements |
|---|---|
| [0.14.1](../peers/0.14.1/README.md) | Current CPU comparison and changes since 0.14.0 |
| [0.14.0](../peers/0.14.0/README.md) | CPU comparison and [original solver and GPU measurements](../release-0.14.0/README.md) |
| [0.13.1](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.13.1-final/README.md) | CPU measurements and [paired comparison](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.13.1-paired-final/README.md) |
| [Earlier releases](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/README.md) | Per-host charts, methods and original measurements |

## Verify or regenerate the archive

The compressed tarball has SHA-256 `001d935d20576eaaf04253ebff58641b8242679fc56cdeed1cc8268cc452e4d4`.
From a clone containing the signed tag, extract the same files without changing your checkout.

```sh
mkdir -p web/history
git archive v0.14.0 benchmarks/results | tar -xf - -C web/history
python benchmarks/history.py web/history/benchmarks/results --output web/history/medians.json.gz
```

[The original integrity manifest](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/presentation-integrity.json) records the historical inputs. The compact test fixture on main preserves all chart medians and paired intervals so the rendering tests still cover the entire corpus.
