mod defs;
mod display;
mod cli;

use crate::cli::Cli;
use crate::display::{Display};

fn main() {
    println!("Hello, world!");

    let cli: Cli = Cli::parse().unwrap();
    
    println!("{:?}", std::env::args());
    let command = std::env::args_os().nth(1).unwrap();
    println!("Command: {}", command.display());

    let primary = Display::enumerate()
        .unwrap()
        .into_iter()
        .find(|display| display.is_primary())
        .unwrap();

    println!("HDR: {:?}", primary.get_hdr_state());
    /*
    set_hdr_state(primary, true).unwrap();

    println!("HDR state: {:?}", get_hdr_state(primary));

    std::process::Command::new(command)
        .spawn()
        .unwrap()
        .wait()
        .unwrap();

    println!("HDR state: {:?}", get_hdr_state(primary));
    set_hdr_state(primary, false).unwrap();
    println!("HDR state: {:?}", get_hdr_state(primary));

     */
}

