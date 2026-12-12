//! Public library surface for Stellar Legacy's deterministic game logic.
//!
//! The binary is intentionally only a Macroquad runtime shell. Keeping the
//! game modules here lets unit tests exercise the same state machine and UI
//! helpers that the published executable uses, while the small public surface
//! remains useful to capture and integration harnesses.

use macroquad::prelude::*;
use macroquad_toolkit::capture;
use macroquad_toolkit::menu::{self, PauseAction};
use macroquad_toolkit::settings::SettingsFeatures;

mod achievements;
mod audio;
mod boot;
mod chronicle;
mod data;
mod game;
mod heritage;
mod save;
mod settings;
mod simulation;
mod state;
mod support;
mod ui;

pub use data::GameData;
pub use game::Game;
/// Campaign persistence seam: found, save and resume a campaign without the
/// Macroquad shell, for save-integrity harnesses.
pub use save::{load_campaign, save_campaign};
pub use state::sim::{founding_faction_ids, SimState};

use macroquad_toolkit::ui::{
    begin_target_audit, begin_target_frame, end_target_audit, neighbours_warm, overlapping_targets,
    smallest_touchable_width, take_audit, undersized_targets, Finding,
};

/// Print what the last captured scene's controls would demand of a touchscreen.
///
/// Three separate faults, in the order they matter. Two controls whose grown
/// hit areas overlap are ambiguous, and a press landing on the wrong control is
/// worse than one landing on nothing. A control too small to *press* is one the
/// standard says a finger cannot reliably reach. A control too small to *see* is
/// one nobody presses on purpose — reachable, but not findable.
fn report_touch_targets(scene: &str) {
    if !neighbours_warm() {
        return;
    }
    let clashes = overlapping_targets();
    for (a, b, area) in &clashes {
        println!("touch[{scene}] AMBIGUOUS: \"{a}\" and \"{b}\" share {area:.0}px²");
    }
    assert!(
        clashes.is_empty(),
        "capture[{scene}] has ambiguous touch targets: {clashes:?}"
    );
    if let Some((width, label)) = smallest_touchable_width(ui::logical_width()) {
        let viewport = ui::logical_width();
        assert!(
            width <= viewport + 0.5,
            "capture[{scene}] target {label:?} needs {width:.0}px, viewport is {viewport:.0}px"
        );
        println!(
            "touch[{scene}] every control clears 44px at {width:.0}px wide (worst: \"{label}\")"
        );
    }
    let under = undersized_targets();
    for (drawn, label) in under.iter().take(8) {
        println!("touch[{scene}] drawn {drawn:.0}px: \"{label}\"");
    }
    if under.len() > 8 {
        println!(
            "touch[{scene}] ...and {} more drawn under 44px",
            under.len() - 8
        );
    }
}

/// Capture scenes are release evidence, so accessibility findings stop the
/// capture rather than becoming another stale text report.
fn assert_capture_accessibility(scene: &str) {
    let text_findings = take_audit();
    if text_findings.is_empty() {
        return;
    }
    let details = text_findings
        .iter()
        .map(|finding| match finding {
            Finding::Overflow { .. } | Finding::LowContrast { .. } | Finding::Collision { .. } => {
                format!("{}: {}", finding.text(), finding.describe())
            }
        })
        .collect::<Vec<_>>();
    panic!(
        "capture[{scene}] text/modal audit failed: {}",
        details.join("; ")
    );
}

/// Window configuration shared by the desktop and capture runtime.
///
/// Native builds open fullscreen when the saved (or default) setting asks for
/// it, so the 1920×1080 canvas maps 1:1 onto a 1080p display instead of being
/// letterboxed into a title-bar-clamped window. Captures keep their exact
/// requested client size.
pub fn window_conf() -> Conf {
    #[allow(unused_mut)]
    let mut conf = capture::capture_window_conf(
        "STELLAR_LEGACY",
        "Stellar Legacy",
        ui::LOGICAL_WIDTH as i32,
        ui::LOGICAL_HEIGHT as i32,
    );
    #[cfg(not(target_arch = "wasm32"))]
    if !capture::capture_requested("STELLAR_LEGACY") {
        conf.fullscreen = game::saved_window_settings(SETTINGS_GAME_NAME).fullscreen;
    }
    conf
}

/// Storage name for settings read before game data loads; matches
/// `game_name` in `assets/data/game_config.json`.
#[cfg(not(target_arch = "wasm32"))]
const SETTINGS_GAME_NAME: &str = "stellar_legacy";

/// Run the game loop and the optional screenshot/capture harness.
pub async fn run() {
    macroquad_toolkit::crash::install_crash_log("stellar_legacy");
    menu::install_with_defaults(
        "stellar_legacy",
        SettingsFeatures {
            audio: true,
            ambience: true,
            fullscreen: true,
            ..Default::default()
        },
        game::default_window_settings(),
    );
    if capture::capture_requested("STELLAR_LEGACY") {
        set_fullscreen(false);
    }
    menu::set_pause_actions(&[
        PauseAction {
            id: "save",
            label: "Save Game",
        },
        PauseAction {
            id: "help",
            label: "Help",
        },
    ]);
    menu::set_settings_page(PauseAction {
        id: "options",
        label: "Display & Council",
    });
    let mut game = Game::new().await;

    if let Some(configs) = capture::CaptureConfig::all_from_env("STELLAR_LEGACY") {
        for config in configs {
            game.begin_capture_scene(&config.scene);
            begin_target_audit();
            macroquad_toolkit::ui::begin_audit();
            macroquad_toolkit::ui::begin_collision_audit();
            let mut frame_no = 0;
            capture::run_capture_once(&config, |dt| {
                frame_no += 1;
                begin_target_frame();
                // Text extents belong to one rendered frame. Clearing the
                // audit here prevents the same button from colliding with its
                // own label on the next capture frame.
                macroquad_toolkit::ui::begin_audit();
                macroquad_toolkit::ui::begin_collision_audit();
                frame(&mut game, dt);
                if frame_no >= config.frames {
                    end_target_audit();
                    report_touch_targets(&config.scene);
                    assert_capture_accessibility(&config.scene);
                }
            })
            .await;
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
        let dt = get_frame_time().min(0.1);
        frame(&mut game, dt);
        analytics.update(game.analytics_playing() && !menu::is_open());
        next_frame().await;
    }
}

/// One frame of the game under the shared menu.
fn frame(game: &mut Game, dt: f32) {
    menu::set_in_game(game.in_game());
    if menu::begin_frame() {
        game.update(dt);
        game.draw();
        menu::end_frame();
    }
    while let Some(event) = menu::take_event() {
        game.handle_menu(event);
    }
}
