//! JSON data loading utilities.
//!
//! Content is embedded at build time. Enemy definitions are checked before
//! gameplay; the remaining content families still need equivalent checks.

use super::{EnemyDef, GameConstants, MapDef, SectorData, TowerDef, UnlocksDef, UpgradeDef};
use macroquad_toolkit::data_loader::load_embedded_json_labeled;

const CONSTANTS_JSON: &str = macroquad_toolkit::include_json_str!("../../assets/constants.json");
const TOWERS_JSON: &str = macroquad_toolkit::include_json_str!("../../assets/towers.json");
const ENEMIES_JSON: &str = macroquad_toolkit::include_json_str!("../../assets/enemies.json");
const SECTORS_JSON: &str = macroquad_toolkit::include_json_str!("../../assets/sectors.json");
const UPGRADES_JSON: &str = macroquad_toolkit::include_json_str!("../../assets/upgrades.json");
const UNLOCKS_JSON: &str = macroquad_toolkit::include_json_str!("../../assets/unlocks.json");
const MAP_JSON: &str = macroquad_toolkit::include_json_str!("../../assets/map.json");

pub fn load_constants() -> GameConstants {
    load_embedded_json_labeled("assets/constants.json", CONSTANTS_JSON)
        .expect("Failed to load constants.json; game requires valid constants")
}

pub fn load_tower_defs() -> Vec<TowerDef> {
    match load_embedded_json_labeled("assets/towers.json", TOWERS_JSON) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Failed to load towers.json: {e}");
            Vec::new()
        }
    }
}

pub fn load_enemy_defs() -> Result<Vec<EnemyDef>, String> {
    let data: Vec<EnemyDef> = load_embedded_json_labeled("assets/enemies.json", ENEMIES_JSON)
        .map_err(|error| format!("assets/enemies.json: {error}"))?;
    super::validation::validate_enemies(&data)?;
    Ok(data)
}

pub fn load_sector_defs() -> Vec<SectorData> {
    match load_embedded_json_labeled("assets/sectors.json", SECTORS_JSON) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Failed to load sectors.json: {e}");
            Vec::new()
        }
    }
}

pub fn load_upgrade_defs() -> Vec<UpgradeDef> {
    match load_embedded_json_labeled("assets/upgrades.json", UPGRADES_JSON) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Failed to load upgrades.json: {e}");
            Vec::new()
        }
    }
}

pub fn load_unlocks() -> UnlocksDef {
    match load_embedded_json_labeled("assets/unlocks.json", UNLOCKS_JSON) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Failed to load unlocks.json: {e}");
            UnlocksDef {
                towers: Default::default(),
                buildings: Default::default(),
                difficulty_weights: Default::default(),
            }
        }
    }
}

pub fn load_map_def() -> MapDef {
    load_embedded_json_labeled("assets/map.json", MAP_JSON)
        .expect("Failed to load map.json; game requires valid map definition")
}
