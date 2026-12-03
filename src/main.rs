//! Last Assembly entry point: window setup and the macroquad main loop.

mod data;
mod engine;
mod game;
mod save;
mod state;
mod ui;

use game::Game;
use macroquad::prelude::*;
use macroquad_toolkit::capture;
use macroquad_toolkit::colors::dark;

fn window_conf() -> Conf {
    // Hand-built Conf means no automatic arming: without this the capture run
    // puts a full game window on the desktop for its whole duration.
    capture::headless::arm("LAST_ASSEMBLY");

    // Built by hand (not capture::capture_window_conf) to keep the
    // sample_count: 0 / high_dpi: false fields this game already relies on;
    // window_width/height still honor the LAST_ASSEMBLY_WINDOW_* overrides so the
    // capture harness can pick a deterministic framebuffer size.
    Conf {
        window_title: "Last Assembly".to_owned(),
        window_width: capture::env_i32("LAST_ASSEMBLY_WINDOW_WIDTH", 1920),
        window_height: capture::env_i32("LAST_ASSEMBLY_WINDOW_HEIGHT", 1080),
        window_resizable: true,
        sample_count: 0,
        high_dpi: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    install_menu();
    let mut game = Game::new().await;

    // Screenshot harness: when LAST_ASSEMBLY_CAPTURE_PATH is set, seed a scene,
    // render deterministic frames, write a PNG, and exit. See
    // docs/screenshot_capture_harness_guide.md.
    if let Some(configs) = capture::CaptureConfig::all_from_env("LAST_ASSEMBLY") {
        for config in configs {
            game.begin_capture_scene(&config.scene);
            capture::run_capture_once(&config, |_dt| frame(&mut game)).await;
        }
        return;
    }

    let mut analytics = macroquad_toolkit::analytics::GameAnalytics::start(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/analytics.json")),
        env!("CARGO_PKG_VERSION"),
        true,
        option_env!("WEBHATCHERY_ANALYTICS_SOURCE"),
    )
    .await;

    loop {
        frame(&mut game);
        let run = game.analytics_run_state();
        analytics.observe_run(run);
        analytics.update(matches!(
            run,
            macroquad_toolkit::analytics::RunState::Playing { .. }
        ));
        next_frame().await;
    }
}

/// Shared settings page and Escape menu. Volume rows show even though the
/// game has no audio yet, so every game offers the same page.
fn install_menu() {
    use macroquad_toolkit::menu::{self, PauseAction};
    let defaults = macroquad_toolkit::settings::GameSettings {
        master_volume: 0.8,
        sfx_volume: 0.8,
        ..Default::default()
    };
    let features = macroquad_toolkit::settings::SettingsFeatures {
        fullscreen: true,
        ..Default::default()
    };
    menu::install_with_defaults("last_assembly", features, defaults);
    if capture::capture_requested("LAST_ASSEMBLY") {
        set_fullscreen(false);
    }
    let strings = data::strings::text();
    menu::set_menu_actions(&[PauseAction {
        id: "options",
        label: &strings.pause.options,
    }]);
    menu::set_pause_actions(&[
        PauseAction {
            id: "save",
            label: &strings.pause.save,
        },
        PauseAction {
            id: "abandon",
            label: &strings.pause.abandon,
        },
    ]);
}

/// One frame of the game under the shared menu.
fn frame(game: &mut Game) {
    if macroquad_toolkit::menu::begin_frame() {
        clear_background(dark::BACKGROUND);
        game.update();
        game.draw();
        macroquad_toolkit::menu::end_frame();
    }
    while let Some(event) = macroquad_toolkit::menu::take_event() {
        game.handle_menu(event);
    }
}
