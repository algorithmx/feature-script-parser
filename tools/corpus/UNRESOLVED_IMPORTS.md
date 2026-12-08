# Unresolved imports of the corpus: what they are

The non-std `import(path : "...")` statements of the pulled models that `corpus/import-map.json` could not resolve (v5): 78 sites naming 63 element ids. Phase 4 of the v6 plan read each id with the session (read-only; `tools/onshape/fetch_imports.mjs`, `unpack_imports.py`); this file is the result (ids only, no sources).

| kind | status | ids |
|---|---|---:|
| the same document | image (BLOB element) | 36 |
| another document | inaccessible (403) | 16 |
| another document | image (BLOB element) | 6 |
| another document | fetched | 4 |
| the same document | element of another type (PARTSTUDIO) | 1 |

A **BLOB** is the image of a feature dialog (`image::import(path : "<element id>", ...)`), which exports no name: such an import is not an unresolved module, and the linter does not report it. A fetched studio is in the manifest and the import map. An inaccessible document (403) is private or deleted: its imports stay unresolved, and the linter says so per file.

## the same document: image (BLOB element) (36)

- `0053f9f2e60cc3b0c8e49ff1` (imported by `featurescript-ray-tracer__258a1950/ray-tracer.fs`)
- `9ac5e3569bf3ff2f1ce13f39` (imported by `featurescript-ray-tracer__258a1950/ray-tracer.fs`)
- `6e494f52017f5856ed6b055f` (imported by `comparing-parts__4112c3e7/compare.fs`)
- `651b4e1c0625515f5f8c7a21` (imported by `hose-routing-public-featurescript__54d06a3b/feature-studio-1.fs`)
- `bb4c161872fababb5baf8dd8` (imported by `fill-pattern-custom-feature__57361ad4/fill-pattern.fs`)
- `e598e4130b076e3e9e6f2cbf` (imported by `fill-pattern-custom-feature__57361ad4/fill-pattern.fs`)
- `2d40cd469e792c44b41b2ea3` (imported by `snap-hook-custom-feature__5738c1f6/snap-hook-feature.fs`)
- `7c4d315216bbe9746320362c` (imported by `featurescript-lighten__573f7d70/lighten.fs`)
- `043497848f0f1de8551a633b` (imported by `spur-gear-custom-feature__5742c8cd/spur-gear-feature-studio.fs`)
- `84e649fcf78ef2cf627fcf5e` (imported by `spur-gear-custom-feature__5742c8cd/spur-gear-feature-studio.fs`)
- `fef5f5ddfcb1594d27c9999c` (imported by `featurescript-box-joint__57612867/box-joint.fs`)
- `bb798dd702fa6d26c8625f17` (imported by `featurescript-laser-joint__578830e4/laser-joint.fs`)
- `4f8bba4c22f54e218425c23b` (imported by `belt-custom-feature__57886eac/belt.fs`)
- `c64a48b07cd880c1a3a30dba` (imported by `belt-custom-feature__57886eac/belt.fs`)
- `c61adf049731998ab3be3355` (imported by `featurescript-lap-joint__578ce95d/lap-joint.fs`)
- `c1ff902a94bd8c5a78ac30bd` (imported by `featurescript-parametric-curve-mahir__578ff8b3/parametric-curve.fs`)
- `e00fb7ee21c2fb221cdd0b48` (imported by `featurescript-parametric-curve-mahir__578ff8b3/parametric-curve.fs`)
- `c07b347c250ef0e21744a3b5` (imported by `featurescript-parametric-surface-mahir__57a62df8/parametric-surface.fs`)
- `f556524ae5717759128e7162` (imported by `featurescript-parametric-surface-mahir__57a62df8/parametric-surface.fs`)
- `cc74e32c4661fa08bea995ae` (imported by `featurescript-kerf-compensation__57df36a8/kerfcompensationoperationtype.fs`)
- `84f03accc4a9d1b667e1a64a` (imported by `featurescript-mortise-tenon-joint__57ebf15e/mortise-tenon-joint.fs`)
- `2b68c88d6cff8044631d941d` (imported by `sheet-metal-shaped-flange-mbartlett__602655ef/sheetmetalshapedflange-fs.fs`)
- `9b0d54746792ecf0c1c395b8` (imported by `featurescript-surface-pattern__6988ff60/surface-pattern.fs`)
- `48b129c6e2a454acde3a3baf` (imported by `featurescript-wiring__6dff8f67/feature-studio-1.fs`)
- `87ad57ff25961bfc9686bd3e` (imported by `featurescript-wiring__6dff8f67/feature-studio-1.fs`)
- `63d4be0a1f59761ee7a156bb` (imported by `measure-value__77baa815/measure-value.fs`)
- `f7f809d4855e3ddd0fc6e3b6` (imported by `featurescript-setback-fillet-mahir__833dffab/setback-fillet.fs`)
- `a71ab7a335d49b5dc6bcfeea` (imported by `featurescript-point-pattern__9fca78cb/point-pattern.fs`)
- `242e45cd190ed49e336efbaf` (imported by `sheet-metal-model-plus-mbartlett__a39db761/sheetmetalstart-fs.fs`)
- `8190f12a75ccfe4b4dbc21b9` (imported by `featurescript-sculpt-surface__b8730d44/sculpt-face.fs`)
- `2f89028ef1b2053fa8c25564` (imported by `sheet-metal-overcut-dogbone-mbartlett__b99915c0/cornerovercut.fs`)
- `56821b2d91dc47a11c06f3d6` (imported by `featurescript-sweep-normal-mahir__ba3c5f08/sweep-normal.fs`)
- `18d2fb2936d1b08e97191d99` (imported by `deprecated-australian-beams-2-0-mbartlett__cfcc264d/beam-fs.fs`)
- `514bfde822a8cbb63f0fee24` (imported by `deprecated-australian-beams-2-0-mbartlett__cfcc264d/beam-fs.fs`)
- `ef3abca5caad71bf51fc91d8` (imported by `deprecated-australian-beams-2-0-mbartlett__cfcc264d/beam-fs.fs`)
- `eca24a12a4d80c8592fcc3c0` (imported by `featurescript-beams-deprecated-use-built-in-frame-feature__e15c2c66/beam-profiles.fs`)

## another document: inaccessible (403) (16)

- `aac1a3515dfbe3c59add39f8`
- `26787e40236cd7770b53270a`
- `d255cc1b72d83f613495f726`
- `238a5aafb6e5b57d2d5d19bd`
- `31087988feacdac14b1c9f12`
- `c6b8188181f340be01627764`
- `091b30364a4e7d92ca08d39b`
- `26f5a959108fe4a2e14e19f6`
- `da96157791a8b73b15006e1d`
- `a75ab01def146a42f55baa7f`
- `00fafd10c20f72cf8b91a052`
- `0dc001b527bdec2e78360668`
- `132a3e195fda138a52be888f`
- `419327cebb70c432efa65cad`
- `bc5fe4e8eb22a0fac8a5c394`
- `09b03e7e778d6671aebb9e4b`

## another document: image (BLOB element) (6)

- `0d07541ee05cb0dbce47a18f`
- `adbd3c6b4cec47f5b4ee427d`
- `e1a82e9454592611b62baa76`
- `eff7f4c9ffc184a53c81159a`
- `f0935adaba461fc461ec3b78`
- `cd08a2b73e8f36bcd67ffd6b`

## another document: fetched (4)

- `122e9c05336ae06fac21756c`
- `dc97a57ebdf1da670f50657a`
- `22d17eb94c85900576fbf53e`
- `81858a9ae2c1683847d4a5b0`

## the same document: element of another type (PARTSTUDIO) (1)

- `18e15609f3d140fa46cd9afb` (imported by `deprecated-australian-beams-2-0-mbartlett__cfcc264d/beam-fs.fs`)

