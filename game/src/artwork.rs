//! The licensed town and character data ships with the game. All ranges refer
//! to this specific release. Validate the whole file before parsing any entry.
use sha2::{Digest, Sha256};
use std::sync::OnceLock;

const SHA256: &str = "8842853412cdeb9192f2c3d64150ce969a46716882e123271e8904e04412167c";
const ENTRIES: &[(usize, usize)] = &[
    (9, 1292806),         // town0_1k.png
    (1292806, 2510048),   // town1_1k.png
    (2510048, 3701141),   // town2_1k.png
    (3701141, 4964060),   // town3_1k.png
    (4964060, 6214167),   // town4_1k.png
    (6214167, 7578580),   // town5_1k.png
    (7578580, 9954868),   // residents.bin
    (9954868, 11004726),  // shorehand.bin
    (11004726, 11308998), // boss_glacier_rimescale_wyrm.mesh
    (11308998, 11602440), // boss_sunfire_sunscorched_wyrm.mesh
    (11602440, 11922756), // boss_sylvan_emerald_wyrm.mesh
    (11922756, 12296922), // creature_emerald_satyr_stalker.mesh
    (12296922, 12577638), // creature_frostbound_skeleton.mesh
    (12577638, 12896514), // creature_mire_bog_hag.mesh
    (12896514, 13229328), // creature_razorback_boar_raider.mesh
    (13229328, 13505928), // creature_wailing_banshee_specter.mesh
    (13505928, 13913244), // crypt_bone_reaver.mesh
    (13913244, 14419734), // desert_dune_scorpion.mesh
    (14419734, 14672118), // frontier_brigand_raider.mesh
    (14672118, 14950638), // gravebolt_lich_necromancer.mesh
    (14950638, 15314796), // hero_mage_bloodmoon_warlock.mesh
    (15314796, 15753174), // hero_mage_sunmesa_pyromancer.mesh
    (15753174, 16147056), // hero_warrior_crimson_templar.mesh
    (16147056, 16475304), // hero_warrior_darklands_dreadknight.mesh
    (16475304, 16741470), // hero_warrior_orc_starter.mesh
    (16741470, 17042436), // jungle_sabertooth.mesh
    (17042436, 17528412), // magma_cinder_golem.mesh
    (17528412, 17782680), // mossback_stone_golem.mesh
    (17782680, 18112086), // timberwolf_stalker.mesh
    (18112086, 18230772), // tool_blacksmith_forge_hammer.mesh
    (18230772, 18358938), // tool_druid_moss_stave.mesh
    (18358938, 18462624), // tool_guard_halberd_spear.mesh
    (18462624, 18587082), // tool_orc_notched_war_axe.mesh
    (18587082, 18686046), // tool_ranger_recurve_shortbow.mesh
    (18686046, 22180458), // fort.bin
    (22180458, 31694258), // frontier.bin
    (31694258, 36008574), // town.bin
    (36008574, 39227942), // collection.bin
    (39227942, 40034334), // venom.mesh
    (40034334, 40329354), // distant resident detail
];

fn load() -> Result<Vec<u8>, String> {
    let path = if let Some(p) = std::env::var_os("MOONVEIL_ART_FILE") {
        std::path::PathBuf::from(p)
    } else {
        std::env::current_exe()
            .map_err(|e| e.to_string())?
            .with_file_name("Shoals.dat")
    };
    let help = "Run the matching Moonveil Shoals installer again to restore the game data.";
    if std::fs::metadata(&path).map(|m| m.len()).ok() != Some(ENTRIES.last().unwrap().1 as u64) {
        return Err(format!("Missing or incomplete Shoals.dat. {help}"));
    }
    let bytes = std::fs::read(path).map_err(|e| format!("Cannot read Shoals.dat ({e}). {help}"))?;
    if format!("{:x}", Sha256::digest(&bytes)) != SHA256 {
        return Err(format!(
            "Shoals.dat belongs to a different build or is damaged. {help}"
        ));
    }
    Ok(bytes)
}

fn data() -> &'static Result<Vec<u8>, String> {
    static ART: OnceLock<Result<Vec<u8>, String>> = OnceLock::new();
    ART.get_or_init(load)
}

pub(crate) fn check() -> Result<(), String> {
    data().as_ref().map(|_| ()).map_err(Clone::clone)
}

pub(crate) fn bytes(i: usize) -> &'static [u8] {
    let (start, end) = ENTRIES[i];
    &data()
        .as_ref()
        .expect("Install Shoals and set MOONVEIL_ART_FILE to its Shoals.dat")[start..end]
}

#[test]
fn data_layout_matches_the_installed_game() {
    check().unwrap();
    let mut offset = b"MVSHOALS\x01".len();
    for &(start, end) in ENTRIES {
        assert_eq!(offset, start);
        assert!(end > start);
        offset = end;
    }
    assert_eq!(offset, data().as_ref().unwrap().len());
}
