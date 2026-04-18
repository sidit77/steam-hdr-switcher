#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod defs;
mod display;
mod cli;

use std::process::Command;
use crate::cli::{Cli, StartHdrAction, StopHdrAction};
use crate::display::{Display, HdrState};

fn main() {
    let cli: Cli = Cli::parse()
        .expect("Failed to parse command line arguments");
    println!("{:#?}", cli);

    let displays = Display::enumerate()
        .expect("Failed to enumerate displays")
        .into_iter()
        .filter_map(|display| cli
            .display_configs
            .iter()
            .find(|c| c.filter.matches(&display))
            .and_then(|c| display
                .get_hdr_state()
                .inspect_err(|e| println!("Failed to get HDR state: {e:?}"))
                .ok()
                .filter(|state| *state != HdrState::Unsupported)
                .map(|state| (display, state, c.start_action, c.stop_action)))
        )
        .collect::<Vec<_>>();

    for (display, state, start_action, _) in &displays {
        let should_hdr_be_enabled = *start_action == StartHdrAction::Enable;
        let is_hdr_enabled = *state == HdrState::Enabled;
        println!("Current HDR state of display {}: {:?}", display.source.id, state);
        if should_hdr_be_enabled != is_hdr_enabled {
            println!("Setting HDR state of display {} to {}", display.source.id, should_hdr_be_enabled);
            display.set_hdr_state(should_hdr_be_enabled)
                .unwrap_or_else(|e| println!("Failed to set HDR state: {e:?}"));
        }
    }

    println!("Launching game...");
    Command::new(cli.command)
        .args(cli.args)
        .spawn()
        .expect("Failed to launch game")
        .wait()
        .expect("Failed to wait for game to close");

    for (display, initial_state, _, stop_action) in &displays {
        let should_hdr_be_enabled = match stop_action {
            StopHdrAction::Enable => Some(true),
            StopHdrAction::Disable => Some(false),
            StopHdrAction::Restore => Some(*initial_state == HdrState::Enabled),
            StopHdrAction::Ignore => None,
        };
        if let Some(should_hdr_be_enabled) = should_hdr_be_enabled {
            let current_state = display.get_hdr_state().unwrap_or_default();
            println!("Current HDR state of display {}: {:?} (before: {:?})", display.source.id, current_state, initial_state);
            if current_state == HdrState::Unsupported { continue; }
            let is_hdr_enabled = current_state == HdrState::Enabled;
            if should_hdr_be_enabled != is_hdr_enabled {
                println!("Setting HDR state of display {} to {}", display.source.id, should_hdr_be_enabled);
                display.set_hdr_state(should_hdr_be_enabled)
                    .unwrap_or_else(|e| println!("Failed to set HDR state: {e:?}"));
            }

        }
    }
}

