# Reading Valheim files in Moonveil Shoals 45

Use the Windows executable to inspect a plan, a world or a character as local JSON. The command exits before the game opens. It leaves the source files alone. It does not load mods, upload data, place buildings in Shoals or change your Shoals save.

## Read a file

Open PowerShell in the folder containing `Moonveil Shoals.exe`. In this example, a plan named `Hall.blueprint` is in Downloads. Change the input path to your file. Choose an output filename that does not already exist.

```powershell
$inputFile = "$HOME\Downloads\Hall.blueprint"
$report = "$HOME\Downloads\Hall-report.json"
& ".\Moonveil Shoals.exe" --valheim-read $inputFile --valheim-output $report | Out-Null
if ($LASTEXITCODE -eq 0) {
    $plan = Get-Content -Raw -LiteralPath $report | ConvertFrom-Json
    $plan.piece_count
    $plan.pieces | Select-Object -First 5
}
```

Exit code 2 indicates a read or output error. Check that the source file is complete and the output path is new. Without `--valheim-output`, the command writes JSON to standard output when the host captures it. Large world reports can exceed 100 MB. Open those with a streaming JSON reader.

For a local Windows save, look under `%USERPROFILE%\AppData\LocalLow\IronGate\Valheim`. Use a completed save or a copy of the files together. Reports can contain character names, seeds, world IDs and exact locations. Review them before sharing.

## Choose the source

| File | Supported layout | Report |
| --- | --- | --- |
| `.blueprint` | PlanBuild text, including headerless and sectioned plans | Local piece transforms, prefab names, categories, snap points and counts of skipped rows |
| `.vbuild` | BuildShare text with a quaternion followed by position | Local piece transforms and prefab names |
| `.db` | World versions 26–39 | World objects with a nonzero creator property, elapsed time and zone counts |
| `.fwl` or `.fwl2` | Versions 26–39 or 40–42 respectively | World name, seed, world ID, generator version and counts of starting keys and player history records |
| `.chunks` or `.chunk` | Versions 40–42 | Objects with a nonzero creator property across the indexed files or in one chunk |
| `.db2` | Versions 40–42 | Elapsed time, generated zones, location counts and global key count. Object placements live in the chunks. |
| `.fch` | Profile versions 36–47 | Character name, per-world home, spawn, logout and death positions, map sizes, embedded player data size and version when present. The reader verifies the SHA-512 digest. |

For a world directory, select `_main.N.chunks` from a completed save with a matching `_main.N.ok` marker. Keep the corresponding `.chunk` files beside the index. The reader uses the exact chunk revisions in the index. You choose the save number. For a single-file world, select the `.db` for placements and read the `.fwl` separately if you need its seed or ID. Match `world_uid` to the entries in the character's `worlds` list to find a home or logout point.

## Study a building

In a plan, `pieces` is the assembly in file order. A world report covers every matching object across the input. Filter its `pieces` by position around a known home or landmark to isolate a building. A creator tag can also occur on other objects. Untagged pieces are omitted. The reader does not infer which pieces form one building or who built it.

- `space` identifies local plan or world coordinates. `position` and `scale` use X, Y, Z order, with Y up. `origin_bounds` gives the minimum and maximum piece origins. Mesh dimensions are unavailable.
- `quaternion_xyzw` keeps the saved four components when supplied. When the file stores Euler angles, the report keeps them in `euler_xyz_deg` and derives the quaternion by applying Z, X, then Y. Angles between right angles and tilted pieces are retained. Compact saves already quantize angles in half-degree steps.
- World files identify prefabs by a signed `prefab_hash`. The reader provides likely names for common pieces. A null `prefab` means the hash is outside that list. Hash collisions are possible.
- Optional Expand World or Infinity Hammer fields can add `chance`, `group` and `has_object_data`. All candidate rows are included. The reader leaves alternatives unresolved and skips embedded object data, signs, terrain changes and nested plan expansion.

## Limits and checks

Use UTF-8 plans up to 16 MiB with lines up to 64 KiB. The reader accepts up to 400,000 reported pieces, 400,000 snap points and 10 million scanned world objects. The input limits are 512 MiB for a database or all indexed chunk files combined, 64 MiB for a single chunk, character, DB2 file or decompressed zone block, and 4 MiB for an index or metadata file. An index may reference up to 4,096 chunks. Unsupported binary versions, broken counts, bad character digests and malformed piece rows stop the read. Extract archives first. Inventory, skills, map images and event payloads are outside this report.

The reader passed checks against 21 local databases, 70 world metadata files and 130 character files. Each source's SHA-256 was unchanged after inspection. Those samples covered database versions 26, 27, 29 and 32–36, metadata versions 26–29 and 32–36, and character versions 36–43. Four public PlanBuild examples preserved all 23 piece transforms, including nine off-axis rotations. The other accepted versions, including the 40–42 world directory layouts, were checked with small synthetic inputs. BuildShare and the optional mod fields also had synthetic coverage only.

The format references are [PlanBuild piece records](https://github.com/sirskunkalot/PlanBuild/blob/master/PlanBuild/Blueprints/PieceEntry.cs), [Expand World blueprint fields](https://github.com/JereKuusela/valheim-expand_world_data/blob/main/docs/blueprints.md), [legacy Valheim save tools](https://github.com/Kakoen/valheim-save-tools/blob/db44876c6eeed70530468e63eca2c211b0e771fc/valheim-save-tools-lib/src/main/java/net/kakoen/valheim/save/archive/save/Zdo.java) and [fejdit's world and character formats](https://github.com/community-valheim-tools/fejdit/tree/b2bc4b381da26d3d97cce0eb05ab3c93ad17513f/src/format).
