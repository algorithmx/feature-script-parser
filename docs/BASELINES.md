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

| report | unmapped (`v16`) | mapped (`v16map`) |
|---|---|---|
| `models_mirror` | `0e851bbec08b927cc72ebd783ca31c053aa3293af7046b04ad86adb3d616f4f5` | `4c97eec423117cb10b0cc46a118d0a81143c57b727fa5108590c78e9a230ad6a` |
| `models_snap` | `7557c8061508db29a71f3f35e0da60fa089807dfe155561af200613b8e050076` | `7bc090679ce114bf0cbcd67fb36569b93dd171ba01ed1a3eff3ca18d7b78a66f` |
| `models_nostd` | `c5559e7a37e07cdb1afe1319f28c3c0d946deadf061f6a12ac7e143251970bcb` | `3c67d437ebcc426ca2664403ee5b3b57f6bb86f204d9c81b34ddb0d72c3194e0` |
| `snap_self` | `ba00f776a160dd5c0817c1ef31abc2b94c3761687e57fbce784796c79a4fc518` | `ba00f776a160dd5c0817c1ef31abc2b94c3761687e57fbce784796c79a4fc518` |
| `snap_mirror` | `bca8a6f2ad9aed1248dcfdba57546d8ff2f16ec18b3557546496a0f977e80c22` | `bca8a6f2ad9aed1248dcfdba57546d8ff2f16ec18b3557546496a0f977e80c22` |
| `mirror_self` | `2dc97a582a010a5617386c3c34174ace41f8d1d1de2013806916ff7576e9fa97` | `2dc97a582a010a5617386c3c34174ace41f8d1d1de2013806916ff7576e9fa97` |
| **all** | `da660dc81d1bc415cb83e7acf2ad7d76b40fabaf88f38d0a02cb74afaa268419` | `827bb8e48b9d168df8b43ef9eb5df12b4c76e057b0c653cae60bfd48decae637` |

The last three reports are the std copy and the snapshot, which the import map does not
touch; the first three are the models, where the map resolves the element ids the
unmapped run cannot.


## The mutation suites

Each suite is 40 mutants per class (the first two) or 4 (the third); the digest is over
the whole `results.json`, every mutant's diagnostics and its detection flags.

| suite | digest (tag `-v17`) |
|---|---|

| `mutation-v6p4` | `1120669f545d0186864970f1e96e38136c285cc77960f19c8a13c450a3b25538` |
| `mutation-v6p4map` | `8ad3832f670c3718bbcd5c387d0c2ab6ce61a826e311b82b3c2753eaa289a07f` |
| `mutation-p2b` | `307d9de175e022e2b6302ecc8d94c9dc07d3edeb9e8e170acad2275473745591` |

The `-v17` tag is the current one: `increment-operator` became an error in the session
of 2026-12-08 (Onshape refuses `++` and `--`), which moved the 40 + 40 + 3 records of that
class. The `-v16` tag is the state before.


## Peak memory

One `fscript lint` process over the 142 mapped models, with the mirror and the import
map:

    /usr/bin/time -f '%M' fscript lint corpus/tmp-models \
        --std onshape-std-library-mirror --import-map corpus/import-map.json --format json

| measured | peak RSS |
|---|---|
| 2026-12-08 (`runs/release-final`) | 165,384 KiB |
| 2026-12-09 (`runs/release-final2`) | 165,668 KiB |
| 2026-12-09 (the baseline of this tree) | 164,944 KiB |

The figure is recorded by hand in the run directory (`rss.txt`); the audit's history is in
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
