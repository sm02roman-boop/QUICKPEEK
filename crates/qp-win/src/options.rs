//! Command-line options of `qp-probe`.

use std::ffi::OsString;
use std::path::PathBuf;

pub const USAGE: &str = "\
qp-probe: checks how QuickPeek would see File Explorer.

By default it only observes: every key still reaches Windows.

Options:
  --act          intercept Space, Esc, Left and Right as QuickPeek would,
                 and move the selection with Left and Right
  --watch        also report Windows focus and selection events
  --log <file>   log file to append to (default: qp-probe.log)
  --help         show this text

Press Ctrl+C in this window to stop.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub act: bool,
    pub watch: bool,
    pub help: bool,
    pub log: PathBuf,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            act: false,
            watch: false,
            help: false,
            log: PathBuf::from("qp-probe.log"),
        }
    }
}

impl Options {
    /// Parses the arguments after the program name.
    pub fn parse(arguments: impl IntoIterator<Item = OsString>) -> Result<Self, String> {
        let mut options = Self::default();
        let mut arguments = arguments.into_iter();
        while let Some(argument) = arguments.next() {
            match argument.to_str() {
                Some("--act") => options.act = true,
                Some("--watch") => options.watch = true,
                Some("--help" | "-h" | "/?") => options.help = true,
                Some("--log") => {
                    options.log = arguments
                        .next()
                        .filter(|value| !value.to_string_lossy().starts_with("--"))
                        .ok_or("--log needs a file name")?
                        .into();
                }
                _ => return Err(format!("unknown option: {}", argument.to_string_lossy())),
            }
        }
        Ok(options)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(arguments: &[&str]) -> Result<Options, String> {
        Options::parse(arguments.iter().map(OsString::from))
    }

    #[test]
    fn default_is_observe_only() {
        let options = parse(&[]).unwrap();
        assert!(!options.act);
        assert!(!options.watch);
    }

    #[test]
    fn flags_and_log_path_are_read() {
        let options = parse(&["--act", "--watch", "--log", "out file.txt"]).unwrap();
        assert!(options.act && options.watch);
        assert_eq!(options.log, PathBuf::from("out file.txt"));
    }

    #[test]
    fn mistakes_are_rejected_rather_than_ignored() {
        assert!(parse(&["--activate"]).is_err());
        assert!(parse(&["--log"]).is_err());
        assert!(parse(&["--log", "--act"]).is_err());
    }
}
