# Baselines

The digests the linter's output is compared against. A digest is computed over the
normalized diagnostics of a report - the file (relative to the corpus root), the byte
offset, the rule, the severity, the message and the basis - sorted, so it is the same on
every machine and holds no third-party source.

    python3 tools/corpus/same.py --digest <run>            the six reports of a run
    python3 tools/corpus/same.py --digest-file <file>       one JSON file (a mutation suite)

`tools/gate.sh` reproduces the runs and compares them against `docs/baselines.json`. The
runs themselves are **not** in the repository: the corpus is third-party work with no
stated license, and the runs quote it. The digests are what a change is measured against.

This file is generated from `docs/baselines.json`; edit that one
(`python3 tools/update_baselines.py`).

## The corpus

Six reports per run: the models against the mirror, against the snapshot and without a
std copy; the std snapshot against itself and against the mirror; the mirror against
itself.

| report | unmapped (`v19`) | mapped (`v19map`) |
|---|---|---|
| `mirror_self` | `2dc97a582a010a5617386c3c34174ace41f8d1d1de2013806916ff7576e9fa97` | `2dc97a582a010a5617386c3c34174ace41f8d1d1de2013806916ff7576e9fa97` |
| `models_mirror` | `db5b184a54bbb1a61998746844f467e17303811992a9f1348c3878e1d42ff16b` | `2b41829d1d8f55b9ef14e35eac6ab9e9f238df68aac5ab12eab63d4f7d438461` |
| `models_nostd` | `f0d1991ddd31c1621c2c06493639d19faf0b6391aad229581b2422767b8e9265` | `bddbe81cb01e7d5b7ed3d42de154755393ad066dbf2fa9995efa59e05078a087` |
| `models_snap` | `1a1210b5ad6c2bfa03e45ec72b27ad2e8d9c85c709c23892d2574819ad1d8e32` | `4769775642ff963d0063f408e5779ef8f4b5f5af67060b31edea7f2f8df09e21` |
| `snap_mirror` | `2e3653aaae48ebe706df883efbba66086d12cfd2d532d43d88f499ec1ac9611c` | `2e3653aaae48ebe706df883efbba66086d12cfd2d532d43d88f499ec1ac9611c` |
| `snap_self` | `ba00f776a160dd5c0817c1ef31abc2b94c3761687e57fbce784796c79a4fc518` | `ba00f776a160dd5c0817c1ef31abc2b94c3761687e57fbce784796c79a4fc518` |
| **all** | `8ddc785dc22ad9532be08a6841d6f3cb1628d9014e38f85a6d35b2d56705358b` | `61bb3cc733b076348306aa548987048900857833b1b4156c6728868cd2c0fb57` |

The last three reports are the std copy and the snapshot, which the import map does not
touch; the first three are the models, where the map resolves the element ids the
unmapped run cannot.


## The mutation suites

Each suite is 40 mutants per class (the first two) or 4 (the third); the digest is over
the whole `results.json`, every mutant's diagnostics and its detection flags.

| suite | digest (tag `-v18`) |
|---|---|

| `mutation-v6p4` | `1664b8308b9c128588d8e1be4faf8fbc11e54f7ade4a6e92156bf18abbcda833` |
| `mutation-v6p4map` | `f2ec485526230ddcec3ebcdb3bb0d4ba380b34bc5b63c1ffaa49fe798c200599` |
| `mutation-p2b` | `28c212f6ec429499996f60072bcb5b0b72764d49da66a0fe789f619b6db91f13` |

The `-v18` tag is the current one for the mutation suites: the order of two findings of
the same rule at the same place is decided by their message now, so that the order does
not depend on the order the passes ran in (the hardening round). 101 records moved, and
every one of them only in that order: no finding changed. The `-v17` tag is the state
before it, and `-v16` the state before `increment-operator` became an error (the session
of 2026-12-08: Onshape refuses `++` and `--`), which moved the 40 + 40 + 3 records of that
class.

The corpus moved to `-v19` when the linter learned the history of the Standard Library
(the arities and the definition fields of its exported functions): a file written against
an older std is no longer reported for a signature the std had then. Seven findings left
the corpus reports (one `call-arity` and six `unknown-definition-field`), and none
appeared. The differential against Onshape (49 studios) counted 33 findings Onshape does
not mark statically; it is 26 now, the eight of the "std copy version gap" class down to
one (the one the std mirror cannot settle).


## Peak memory

One `fscript lint` process over the 142 mapped models, with the mirror and the import
map:

    /usr/bin/time -f '%M' fscript lint corpus/tmp-models \
        --std onshape-std-library-mirror --import-map corpus/import-map.json --format json

| measured | run | peak RSS |
|---|---|---|
| 2026-12-08 | `runs/release-final` | 165,384 KiB |
| 2026-12-09 | `runs/release-final2` | 165,668 KiB |
| 2026-12-09 | `runs/release-milestone1` | 166,504 KiB |

The figure is recorded in the run directory (`rss.txt`); the audit's history is in
`docs/MEMORY_AUDIT.md`. The corpus gate ran at 8 GB before the leak fix of 2026-12-08
and at 263 MB after it.

## What the baselines were measured with

| | |
|---|---|
| standard library copy | `onshape-std-library-mirror` at `a2a7b13ea823f144b20d27198043aea35a64d928` (FeatureScript 2960) |
| std snapshot | `std-3132-snapshot` (FeatureScript 3132) |
| toolchain | rustc 1.99.1 / cargo 1.99.1 |

The binary's digest identifies the build the digests were measured with; it changes with
any source change, so it is a label for the baseline, not a gate.
