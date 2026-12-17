# Artwork in Shoals 45.4

The Windows installers include the art needed for the whole game. This page covers the new artwork since 32. [Credits](CREDITS.md), [software and landscape notices](THIRD-PARTY.md) and the [reserve catalogue](game/assets/woodland/Reserve.md) cover earlier material. The software license does not relicense artwork or the optional graphics runtime.

## How the artwork ships

| Source | Use in Shoals | Distribution |
| --- | --- | --- |
| Fantasy and Gothic packs listed below | People, enemies, weapons, furniture and buildings | The supplied commercial and personal use licenses allow inclusion in games and renders. The converted meshes, lower-detail resident models and six portrait maps ship with the installed game in `Shoals.dat`. No standalone downloads of the models or their textures. |
| [Avramania](https://www.avramania.com/) Free Collection | Camp, castle and household props | CC0. Some are baked into the same scenery as licensed props. |
| [Polyy.AI 3D Zombies](https://polyyai.itch.io/3d-zombies-pack) | Ragged zombie | CC0. The converted game mesh is in the source tree. |
| [Loafbrr Modular Wood Structures](https://loafbrr.itch.io/modular-wood-structures) | Wood planks and shingles | CC0. Four maps are in the source tree. |
| [Shoals shore stones](game/src/island/homestead/stones.py) | Six collectible shapes with two levels of detail | Original geometry generated from octahedra. Run the script to regenerate pebbles.bin. |

See the [pack notices](ART-NOTICES.txt) for the exact publisher terms, including the restrictions on standalone stock redistribution, machine learning and endorsement. A copy of a game does not grant permission to extract and reuse its characters. Sign lettering uses an installed Windows font. No font file ships with Shoals.

## Source inventory

The list groups original model filenames by the supplied pack. These are source names, not download links. The game uses converted meshes with custom animation, materials and detail levels. The [Windows build guide](packaging/README.md) explains how to run a local build with the matching game data.

### Fantasy Buildings Part1

- `bldg_dwarf_stone_cottage.glb`

### Fantasy Buildings Part2

- `bldg_elf_cottage_b.glb`
- `bldg_elf_warden_spire.glb`
- `bldg_human_frontier_watchtower.glb`
- `bldg_human_timber_cottage_b.glb`

### Fantasy Buildings Part3

- `bldg_orc_apothecary_yurt.glb`
- `bldg_orc_hide_cottage.glb`
- `bldg_orc_shaman_hall.glb`
- `bldg_orc_sunmesa_watchtower.glb`

### Fantasy Characters

- `hero_mage_sunmesa_pyromancer.glb`
- `hero_warrior_crimson_templar.glb`
- `hero_warrior_orc_starter.glb`
- `npc_foreman_tomas_sawmill.glb`
- `npc_villager_dwarf_female_farmer.glb`
- `npc_villager_elf_female_botanist.glb`
- `npc_villager_elf_male_warden.glb`
- `npc_villager_human_female_innkeeper.glb`
- `npc_villager_human_male_blacksmith.glb`
- `npc_villager_human_male_merchant.glb`

### Gothic SciFi Characters

- `hero_mage_bloodmoon_warlock.glb`
- `hero_warrior_darklands_dreadknight.glb`

### Modular Interiors Part1

- `kit_gothic_column.glb`
- `kit_gothic_window_wall.glb`

### Modular Interiors Part2

- `kit_stone_column.glb`
- `kit_stone_window_wall.glb`
- `kit_timber_column.glb`
- `kit_timber_window_wall.glb`

### Avramania Free Collection

- `mdvl_camp_cooking_tripod_01.glb`
- `mdvl_camp_pack_load_firewood_01.glb`
- `mdvl_camp_ridge_tent_01.glb`
- `mdvl_castle_banner_01.glb`
- `mdvl_dungeon_rubble_01.glb`
- `mdvl_dungeon_skull_01.glb`
- `mdvl_dungeon_wall_torch_01.glb`
- `mdvl_dungeon_web_01.glb`
- `mdvl_interiors_candle_01.glb`
- `mdvl_interiors_chair_01.glb`
- `mdvl_interiors_painting_01.glb`
- `mdvl_interiors_pot_01.glb`
- `mdvl_interiors_pottedplant_01.glb`
- `mdvl_interiors_rug_01.glb`
- `mdvl_interiors_shelf_01.glb`
- `mdvl_interiors_woodpile_01.glb`
- `mdvl_interiors_workbench_01.glb`

### 3D Zombies Pack

- `zombie_ragged.glb`

### Creatures And Bosses Part1

- `creature_crypt_bone_reaver.glb`
- `creature_frostbound_skeleton.glb`
- `creature_gravebolt_lich_necromancer.glb`
- `creature_magma_cinder_golem.glb`
- `creature_mire_bog_hag.glb`
- `creature_venomfang_spider.glb`
- `creature_wailing_banshee_specter.glb`

### Creatures And Bosses Part2

- `creature_desert_dune_scorpion.glb`
- `creature_emerald_satyr_stalker.glb`
- `creature_frontier_brigand_raider.glb`
- `creature_jungle_sabertooth.glb`
- `creature_mossback_stone_golem.glb`
- `creature_razorback_boar_raider.glb`
- `creature_timberwolf_stalker.glb`

### Creatures And Bosses Part3

- `boss_glacier_rimescale_wyrm.glb`
- `boss_sunfire_sunscorched_wyrm.glb`
- `boss_sylvan_emerald_wyrm.glb`

### Fantasy Props Part1

- `furniture_alchemist_potion_bookshelf.glb`
- `furniture_arcane_lectern_spellbook_stand.glb`
- `furniture_blacksmith_iron_anvil_stump.glb`
- `furniture_brass_candle_chandelier.glb`
- `furniture_carved_hearth_fireplace_mantel.glb`
- `furniture_guildhall_weapon_display_rack.glb`
- `furniture_innkeeper_ale_bar_counter.glb`
- `furniture_ironbound_storage_wardrobe.glb`
- `furniture_quilted_timber_bunk_bed.glb`
- `furniture_tavern_oak_feast_table.glb`
- `prop_arcane_citadel_astrolabe_lantern.glb`
- `prop_arcane_citadel_carved_garden_bench.glb`
- `prop_arcane_citadel_central_mage_fountain.glb`
- `prop_arcane_citadel_hero_statue.glb`
- `prop_arcane_citadel_octagonal_flower_planter.glb`
- `prop_arcane_citadel_runecaster_fountain.glb`
- `prop_arcane_citadel_striped_market_kiosk.glb`
- `prop_hidden_gilded_treasure_chest.glb`

### Fantasy Props Part2

- `ruin_dwarven_runestone_pillar.glb`
- `ruin_emerald_temple_pillar.glb`

### Fantasy Props Part3

- `prop_carved_village_bench.glb`
- `prop_crossroads_signpost.glb`
- `prop_dwarf_granite_cistern_well.glb`
- `prop_elf_moonstone_well.glb`
- `prop_elf_starleaf_lantern_post.glb`
- `prop_grain_burlap_sacks.glb`
- `prop_human_cobble_village_well.glb`
- `prop_human_wrought_iron_lantern_post.glb`
- `prop_minotaur_totem_lantern_post.glb`
- `prop_oak_barrels_cluster.glb`
- `prop_orc_horn_iron_brazier_post.glb`
- `prop_stone_ring_campfire.glb`
- `prop_timber_merchant_cart.glb`
- `prop_town_quest_board.glb`
- `prop_wooden_crates_stack.glb`

### Gothic Props

- `furniture_alchemist_cauldron_iron_tripod.glb`
- `prop_dark_citadel_obsidian_runegate_spire.glb`
- `prop_forgekin_brass_brazier_post.glb`
- `prop_troll_carved_stone_totem_well.glb`
- `prop_vampyr_crimson_gargoyle_lantern.glb`
- `prop_wight_ossuary_crypt_well.glb`
- `prop_wight_wrought_skull_lantern_post.glb`
- `relic_infernal_hellforge_crucible_altar.glb`
- `ruin_basalt_fortress_wall_segment.glb`
- `ruin_collapsed_gothic_watchtower.glb`
- `ruin_necropolis_tombstone_cluster.glb`

### Fantasy Weapons Part1

- `tool_blacksmith_forge_hammer.glb`
- `tool_druid_moss_stave.glb`
- `tool_guard_halberd_spear.glb`
- `tool_orc_notched_war_axe.glb`
- `tool_ranger_recurve_shortbow.glb`
