//! Semantic checks for authored game content.

use std::collections::HashSet;

use super::EnemyDef;

pub(super) fn validate_enemies(enemies: &[EnemyDef]) -> Result<(), String> {
    let source = "assets/enemies.json";
    if enemies.is_empty() {
        return Err(format!("{source}: at least one enemy is required"));
    }
    let mut ids = HashSet::new();
    for enemy in enemies {
        if enemy.id.trim().is_empty() || !ids.insert(&enemy.id) {
            return Err(format!(
                "{source}: empty or duplicate enemy id {:?}",
                enemy.id
            ));
        }
        let label = format!("{source}: enemy {}", enemy.id);
        if enemy.tier == 0 || enemy.threat_value == 0 {
            return Err(format!("{label}: tier and threat_value must be positive"));
        }
        if !positive(enemy.base_health) || !positive(enemy.speed) {
            return Err(format!(
                "{label}: base_health and speed must be positive and finite"
            ));
        }
        if !enemy.scrap_reward.is_finite() || enemy.scrap_reward < 0.0 {
            return Err(format!(
                "{label}: scrap_reward must be nonnegative and finite"
            ));
        }
        let multipliers = &enemy.damage_multipliers;
        if ![
            multipliers.ballistic,
            multipliers.laser,
            multipliers.emp,
            multipliers.area_denial,
            multipliers.subversion,
        ]
        .into_iter()
        .all(positive)
        {
            return Err(format!(
                "{label}: damage multipliers must be positive and finite"
            ));
        }
    }
    Ok(())
}

fn positive(value: f32) -> bool {
    value.is_finite() && value > 0.0
}
