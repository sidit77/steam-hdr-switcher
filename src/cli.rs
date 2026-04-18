use crate::display::Display;
use std::collections::VecDeque;
use std::ffi::OsString;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Cli {
    pub display_configs: Vec<DisplayConfig>,
    pub command: OsString,
    pub args: Vec<OsString>,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct DisplayConfig {
    pub filter: DisplayFilter,
    pub start_action: StartHdrAction,
    pub stop_action: StopHdrAction,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum StartHdrAction {
    Enable,
    Disable,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum StopHdrAction {
    Enable,
    Disable,
    Restore,
    Ignore
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum DisplayFilter {
    All,
    Primary,
    Specific(u32)
}

impl DisplayFilter {

    pub fn matches(self, display: &Display) -> bool {
        match self {
            DisplayFilter::All => true,
            DisplayFilter::Primary => display.is_primary(),
            DisplayFilter::Specific(id) => display.source.id == id,
        }
    }

}


impl Cli {

    pub fn parse() -> Result<Self, CliError> {
        let mut args = std::env::args_os()
            .skip(1)
            .collect::<VecDeque<_>>();

        let command_seperator = args
            .iter()
            .position(|arg| arg == "--")
            .ok_or(CliError::NoLaunchCommand)?;

        let mut configs: Vec<DisplayConfig> = args
            .drain(..command_seperator)
            .map(|arg| DisplayConfig::parse(&arg.to_string_lossy()))
            .collect::<Result<_, _>>()?;

        if configs.is_empty() {
            configs.push(DisplayConfig {
                filter: DisplayFilter::Primary,
                start_action: StartHdrAction::Enable,
                stop_action: StopHdrAction::Restore,
            });
        }

        args.remove(0);

        Ok(Self {
            display_configs: configs,
            command: args
                .pop_front()
                .ok_or(CliError::NoLaunchCommand)?,
            args: args.into(),
        })
    }

}

impl DisplayConfig {

    fn parse(s: &str) -> Result<Self, CliError> {
        let [filter, start_action, stop_action] = array_split(s, ':')
           .ok_or_else(|| CliError::MalformedDisplayConfig(s.to_string()))?;
        Ok(Self {
            filter: DisplayFilter::parse(filter)?,
            start_action: StartHdrAction::parse(start_action)?,
            stop_action: StopHdrAction::parse(stop_action)?,
        })
    }

}

impl DisplayFilter {
    fn parse(s: &str) -> Result<Self, CliError> {
        match s {
            "all" => Ok(DisplayFilter::All),
            "primary" => Ok(DisplayFilter::Primary),
            s => s
                .strip_prefix("display")
                .and_then(|id| id.parse::<u32>().ok())
                .map(DisplayFilter::Specific)
                .ok_or_else(|| CliError::InvalidDisplayFilter(s.to_string())),
        }
    }
}

impl StartHdrAction {
    fn parse(s: &str) -> Result<Self, CliError> {
        match s {
            "enable" => Ok(StartHdrAction::Enable),
            "disable" => Ok(StartHdrAction::Disable),
            _ => Err(CliError::InvalidStartAction(s.to_string()))
        }
    }
}

impl StopHdrAction {
    fn parse(s: &str) -> Result<Self, CliError> {
        match s {
            "enable" => Ok(StopHdrAction::Enable),
            "disable" => Ok(StopHdrAction::Disable),
            "restore" => Ok(StopHdrAction::Restore),
            "ignore" => Ok(StopHdrAction::Ignore),
            _ => Err(CliError::InvalidStopAction(s.to_string())),
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum CliError {
    NoLaunchCommand,
    MalformedDisplayConfig(String),
    InvalidDisplayFilter(String),
    InvalidStartAction(String),
    InvalidStopAction(String),
}

fn array_split<const N: usize>(s: &str, p: char) -> Option<[&str; N]> {
    let mut input = s.split(p).fuse();
    let mut result = [""; N];
    for r in &mut result {
        *r = input.next()?;
    }
    input
        .next()
        .is_none()
        .then_some(result)
}