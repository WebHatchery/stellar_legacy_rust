//! Stellar Legacy preferences hosted inside the toolkit's shared Settings page.

use super::Game;
use crate::data::events::EventCategory;
use crate::settings::Phosphor;
use macroquad_toolkit::menu;
use macroquad_toolkit::settings::{
    set_menu_style, MenuStyle, SettingsChoice, SettingsExtension, SettingsSection, SettingsTab,
};

const CRT: &str = "stellar_crt";
const SCANLINES: &str = "stellar_scanlines";
const FLICKER: &str = "stellar_flicker";
const PHOSPHOR: &str = "stellar_phosphor";
const TEXT_SCALE: &str = "stellar_text_scale";
const TUTORIAL: &str = "stellar_tutorial";

const PHOSPHORS: [Phosphor; 3] = Phosphor::ALL;
const TEXT_SCALES: [f32; 4] = [0.75, 1.0, 1.25, 1.5];
const DELEGATION: [(EventCategory, &str); 4] = [
    (
        EventCategory::ImmediateCrisis,
        "delegation_immediate_crisis",
    ),
    (
        EventCategory::GenerationalChallenge,
        "delegation_generational_challenge",
    ),
    (
        EventCategory::MissionMilestone,
        "delegation_mission_milestone",
    ),
    (EventCategory::LegacyMoment, "delegation_legacy_moment"),
];

fn boolean(key: &str, label: &str, value: bool, default: bool) -> SettingsChoice {
    SettingsChoice {
        key: key.to_owned(),
        label: label.to_owned(),
        options: vec!["Off".to_owned(), "On".to_owned()],
        value: usize::from(value),
        default: usize::from(default),
    }
}

fn text_scale(current: f32) -> SettingsChoice {
    let current_preset = TEXT_SCALES
        .iter()
        .position(|scale| (scale - current).abs() < 0.001);
    let mut options: Vec<String> = TEXT_SCALES
        .iter()
        .map(|scale| format!("{:.0}%", scale * 100.0))
        .collect();
    let (value, default) = if let Some(index) = current_preset {
        (index, 1)
    } else {
        options.insert(0, format!("Keep {:.0}%", current * 100.0));
        (0, 2)
    };
    SettingsChoice {
        key: TEXT_SCALE.to_owned(),
        label: "Text size".to_owned(),
        options,
        value,
        default,
    }
}

fn menu_style() -> MenuStyle {
    MenuStyle {
        background: crate::ui::term::bg(),
        card: crate::ui::term::panel(),
        control: crate::ui::term::surface(),
        control_hover: crate::ui::term::surface_hover(),
        edge: crate::ui::term::border(),
        accent: crate::ui::term::primary(),
        text: crate::ui::term::dim(),
        ..Default::default()
    }
}

impl Game {
    /// Publish saved choices before a Settings page can open.
    pub(crate) fn publish_settings(&self) {
        set_menu_style(menu_style());
        let phosphor = PHOSPHORS
            .iter()
            .position(|choice| *choice == self.display.phosphor)
            .unwrap_or(0);
        let display = SettingsSection {
            title: "Display style & guidance".to_owned(),
            choices: vec![
                boolean(CRT, "Title CRT effects", self.display.crt_enabled, true),
                boolean(SCANLINES, "Scanlines", self.display.scanlines, false),
                boolean(FLICKER, "Flicker", self.display.flicker, false),
                SettingsChoice {
                    key: PHOSPHOR.to_owned(),
                    label: "Colour scheme".to_owned(),
                    options: PHOSPHORS
                        .iter()
                        .map(|choice| choice.label().to_owned())
                        .collect(),
                    value: phosphor,
                    default: 0,
                },
                text_scale(self.display.text_scale),
                boolean(
                    TUTORIAL,
                    "Guided tutorial",
                    self.display.tutorial_enabled,
                    true,
                ),
            ],
        };
        let council = SettingsTab {
            label: "Council defaults".to_owned(),
            set_all: Some("Choose who resolves events".to_owned()),
            sections: vec![SettingsSection {
                title: "New voyage defaults".to_owned(),
                choices: DELEGATION
                    .iter()
                    .map(|(category, key)| SettingsChoice {
                        key: (*key).to_owned(),
                        label: category.label().to_owned(),
                        options: vec!["Council".to_owned(), "Delegated".to_owned()],
                        value: usize::from(self.delegation_defaults.is_delegated(*category)),
                        default: 0,
                    })
                    .collect(),
            }],
        };
        menu::set_settings_extension(SettingsExtension {
            general: vec![display],
            tabs: vec![council],
        });
    }

    /// Adopt game-owned preferences after the shared page commits.
    pub(super) fn adopt_settings(&mut self) {
        // Read every committed choice before publishing an updated extension,
        // because publishing replaces the menu's current extension snapshot.
        let display_choices =
            [CRT, SCANLINES, FLICKER, PHOSPHOR, TEXT_SCALE, TUTORIAL].map(menu::settings_choice);
        let delegation_choices =
            DELEGATION.map(|(category, key)| (category, menu::settings_choice(key)));
        let mut display = self.display;
        if let Some(value) = display_choices[0] {
            display.crt_enabled = value == 1;
        }
        if let Some(value) = display_choices[1] {
            display.scanlines = value == 1;
        }
        if let Some(value) = display_choices[2] {
            display.flicker = value == 1;
        }
        if let Some(value) = display_choices[3].and_then(|index| PHOSPHORS.get(index)) {
            display.phosphor = *value;
        }
        if let Some(value) = display_choices[4] {
            let current_is_preset = TEXT_SCALES
                .iter()
                .any(|scale| (scale - self.display.text_scale).abs() < 0.001);
            let preset_index = if current_is_preset {
                Some(value)
            } else {
                value.checked_sub(1)
            };
            if let Some(scale) = preset_index.and_then(|index| TEXT_SCALES.get(index)) {
                display.text_scale = *scale;
            }
        }
        if let Some(value) = display_choices[5] {
            display.tutorial_enabled = value == 1;
        }
        if display != self.display {
            let tutorial_was_enabled = self.display.tutorial_enabled;
            self.display = display;
            if !tutorial_was_enabled && display.tutorial_enabled {
                if let crate::state::GameState::Gameplay(gameplay) = &self.state {
                    self.tutorial_open = !gameplay.sim.tutorial_dismissed;
                }
            } else if !display.tutorial_enabled {
                self.tutorial_open = false;
            }
            self.persist_display();
        }

        let mut delegation = self.delegation_defaults;
        let mut delegation_changed = false;
        for (category, choice) in delegation_choices {
            if let Some(value) = choice {
                if delegation.is_delegated(category) != (value == 1) {
                    delegation.toggle(category);
                    delegation_changed = true;
                }
            }
        }
        if delegation_changed {
            self.delegation_defaults = delegation;
            if let Err(error) =
                crate::settings::save_delegation(&delegation, &self.data.config.game_name)
            {
                self.notifications
                    .warning(format!("Council defaults not saved: {error}"));
            }
        }
        self.publish_settings();
    }
}
