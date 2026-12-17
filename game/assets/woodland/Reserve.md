# Shoals woodland models

The Reserve models are the edited Blender versions of Kenney and Quaternius assets from Poly Pizza. The model inventory identifies the originals as [CC0](https://creativecommons.org/publicdomain/zero/1.0/). Additional bark and rock materials come from [Poly Haven](https://polyhaven.com/license) and include [pine bark](https://polyhaven.com/a/pine_bark), [knotted pine bark](https://polyhaven.com/a/knotted_pine_bark), [rock face 04](https://polyhaven.com/a/rock_face_04) and [pitted mossy rock](https://polyhaven.com/a/rock_pitted_mossy).

The last three columns count triangles per source model across all its variants. The renderer places individual trees from each group separately. The numbers describe the asset library. They are independent of the number of copies visible from a given camera.

| Artist | Model | Placement | Near | Middle | Far |
|---|---|---|---:|---:|---:|
| Kenney | [Grass](https://poly.pizza/m/uEgE0AfnPF) | Seeding grass in coastal and upland patches | 14,408 | 5,904 | 1,801 |
| Kenney | [Plant Small](https://poly.pizza/m/4f6vwL8vo9) | Twin pots on temple entrance ledges | 32,150 | 14,280 | 5,476 |
| Kenney | [Rock](https://poly.pizza/m/96WFhOKCXK) | Basalt outcrops | 7,088 | 2,906 | 883 |
| Kenney | [Rock Flat](https://poly.pizza/m/CrSoV13mCU) | Low slabs in limestone and open ground | 9,338 | 3,828 | 1,164 |
| Kenney | [Rock Flat Grass](https://poly.pizza/m/yuoMJHeVU6) | Grassy stone in woodland and meadow margins | 36,874 | 15,116 | 4,600 |
| Kenney | [Rock Formation](https://poly.pizza/m/pRY9BCFbmQ) | Tall crag and cliff formations | 8,264 | 3,387 | 1,030 |
| Kenney | [Tree](https://poly.pizza/m/QN3Ru02ayU) | Fir in uplands | 28,674 | 11,754 | 3,651 |
| Kenney | [Tree Fall](https://poly.pizza/m/XMvD3AilGv) | Copper larch in meadow margins and ridges | 28,422 | 11,652 | 3,621 |
| Kenney | [Tree Large](https://poly.pizza/m/ORCbG8dslS) | Blue spruce | 28,422 | 11,651 | 3,636 |
| Quaternius | [Autumn Tree](https://poly.pizza/m/2lRubrT6Na) | Autumn canopy | 52,120 | 21,369 | 6,514 |
| Quaternius | [Bush](https://poly.pizza/m/ooG6CkLyE8) | Ground shrubs in scrub, bays and inland woods | 32,040 | 13,134 | 4,010 |
| Quaternius | [Dead Trees](https://poly.pizza/m/F5I0Q7TwO5) | Five independently rooted snags | 49,344 | 20,225 | 5,978 |
| Quaternius | [Fern](https://poly.pizza/m/jqcanvH7D6) | Fern beds in sheltered woodland | 11,376 | 4,664 | 1,436 |
| Quaternius | [Pine Trees](https://poly.pizza/m/oYtDty0fR6) | Ten independently rooted young conifers | 76,584 | 31,397 | 9,573 |
| Quaternius | [Tree](https://poly.pizza/m/i4QMw4L64D) | Spreading broadleaf trees | 50,580 | 20,737 | 6,321 |
| Quaternius | [Twisted Tree](https://poly.pizza/m/8oraKn9m0x) | Red-leaved trees in orchid woods and karst | 36,945 | 15,146 | 4,618 |
| | **Total** | | **502,629** | **207,150** | **64,312** |

The three Kenney tree exports lost their trunks during far-tier decimation. Their runtime meshes retain all the exported foliage and reuse the lightweight wooden stems from the middle tier. This adds 170 triangles to the original total of 64,142.

## Rebuilding the library

The game embeds `reserve.bin` and the eight `reserve_*.png` maps. To regenerate them, start from the edited Shoals 25 Reserve collection. Each model has a directory matching its ID in `inventory.json` with `-near.glb`, `-mid.glb` and `-far.glb` exports. Run the following in the game directory with Python, NumPy, SciPy and Pillow installed.

```text
python tools/bake_reserve.py "path/to/Reserve" assets/woodland reserve-report.json
```

The tool checks all three triangle totals against the inventory for each design. A shared root and scale across the three versions keep each stand in place as the camera moves. The report records source links, roots, bounds, counts and a SHA-256 digest of the final mesh bank.

`render/stands/reserve.rs` selects species from the local terrain zone and tests the support beneath each plant. The number of each model varies across seeds. The highest mesh tier starts at a projected size of 216 pixels. The lowest tier takes over below 51 pixels. Between tiers, complementary pixel masks fade the two silhouettes. Shadows use simpler geometry.

For camera checks, set `SHOALS_RESERVE_VIEWS=1` when running the existing `--detail-study`. Its specimen section then chooses up to one view per source model in the active world. A missing model or a blocked line of sight can reduce the number of views.

