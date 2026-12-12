//! Describes game-owned choices for the shared full-window Settings page.
use crate::data::strings::text;
use crate::save::Settings;
use macroquad_toolkit::settings::{SettingsChoice, SettingsExtension, SettingsSection};

const AUTOSAVE: &str = "autosave";
const START_FAST: &str = "start_fast";
const TUTORIAL_NEXT_RUN: &str = "tutorial_next_run";

/// Add Last Assembly's run preferences to the shared, full-window editor.
pub fn settings_extension(settings: &Settings) -> SettingsExtension {
    let t = &text().settings;
    let title = if settings.save_failed {
        format!("{} - {}", t.title, t.save_error)
    } else {
        t.title.clone()
    };

    SettingsExtension {
        general: vec![SettingsSection {
            title,
            choices: vec![
                SettingsChoice {
                    key: AUTOSAVE.to_owned(),
                    label: t.autosave.clone(),
                    options: vec![t.autosave_off.clone(), t.autosave_on.clone()],
                    value: usize::from(settings.autosave),
                    default: 1,
                },
                SettingsChoice {
                    key: START_FAST.to_owned(),
                    label: t.fast_start.clone(),
                    options: vec![t.fast_start_normal.clone(), t.fast_start_fast.clone()],
                    value: usize::from(settings.default_fast_speed),
                    default: 0,
                },
                SettingsChoice {
                    key: TUTORIAL_NEXT_RUN.to_owned(),
                    label: t.tutorial_label.clone(),
                    options: vec![t.tutorial_skip.clone(), t.tutorial_replay.clone()],
                    value: usize::from(!settings.tutorial_seen),
                    default: 1,
                },
            ],
        }],
        tabs: Vec::new(),
    }
}
