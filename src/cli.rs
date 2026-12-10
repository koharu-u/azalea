use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;

pub(crate) const HELP: &str = "Azalea, a desktop image viewer\n\
\n\
Usage: azalea [--] [IMAGE ...]\n\
       azalea --help | --version\n\
\n\
  IMAGE          Open files in the order given\n\
  --             Treat all following arguments as paths\n\
  -h, --help     Print usage\n\
  -V, --version  Print the version\n";

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Command {
    View(Vec<PathBuf>),
    Help,
    Version,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum InvalidArgument {
    EmptyPath,
    UnknownOption(OsString),
    StandaloneOption(OsString),
}

impl fmt::Display for InvalidArgument {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyPath => write!(f, "An image path cannot be empty."),
            Self::UnknownOption(option) => write!(f, "Unknown option {option:?}."),
            Self::StandaloneOption(option) => write!(f, "Use {option:?} by itself."),
        }
    }
}

pub(crate) fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Command, InvalidArgument> {
    let mut args = args.into_iter();
    let mut paths = Vec::new();
    let mut paths_only = false;

    while let Some(arg) = args.next() {
        if arg.is_empty() {
            return Err(InvalidArgument::EmptyPath);
        }
        if !paths_only {
            let command = match arg.to_str() {
                Some("--") => {
                    paths_only = true;
                    continue;
                }
                Some("--help" | "-h") => Some(Command::Help),
                Some("--version" | "-V") => Some(Command::Version),
                _ if arg.as_encoded_bytes().starts_with(b"-") => {
                    return Err(InvalidArgument::UnknownOption(arg));
                }
                _ => None,
            };
            if let Some(command) = command {
                return if paths.is_empty() && args.next().is_none() {
                    Ok(command)
                } else {
                    Err(InvalidArgument::StandaloneOption(arg))
                };
            }
        }
        paths.push(PathBuf::from(arg));
    }

    Ok(Command::View(paths))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_strings(args: &[&str]) -> Result<Command, InvalidArgument> {
        parse(args.iter().map(OsString::from))
    }

    #[test]
    fn empty_invocation_opens_an_empty_viewer() {
        assert_eq!(parse_strings(&[]), Ok(Command::View(vec![])));
        assert_eq!(parse_strings(&["--"]), Ok(Command::View(vec![])));
    }

    #[test]
    fn preserves_order_spaces_unicode_and_duplicates() {
        let files = ["雪 at dusk.jpg", "second.bmp", "雪 at dusk.jpg"];
        assert_eq!(
            parse_strings(&files),
            Ok(Command::View(files.map(PathBuf::from).into()))
        );
    }

    #[test]
    fn treats_every_argument_after_the_terminator_as_a_path() {
        assert_eq!(
            parse_strings(&["a.png", "--", "-night.jpg", "--version", "--"]),
            Ok(Command::View(
                ["a.png", "-night.jpg", "--version", "--"]
                    .map(PathBuf::from)
                    .into()
            ))
        );
    }

    #[test]
    fn recognizes_long_and_short_information_options() {
        for option in ["--help", "-h"] {
            assert_eq!(parse_strings(&[option]), Ok(Command::Help));
        }
        for option in ["--version", "-V"] {
            assert_eq!(parse_strings(&[option]), Ok(Command::Version));
        }
    }

    #[test]
    fn validates_unknown_options_empty_paths_and_mixed_information_options() {
        assert_eq!(
            parse_strings(&["one.png", "--versoin"]),
            Err(InvalidArgument::UnknownOption("--versoin".into()))
        );
        assert_eq!(parse_strings(&["--", ""]), Err(InvalidArgument::EmptyPath));
        for args in [["--help", "one.png"], ["one.png", "--help"]] {
            assert_eq!(
                parse_strings(&args),
                Err(InvalidArgument::StandaloneOption("--help".into()))
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn preserves_non_unicode_paths_and_still_checks_the_option_prefix() {
        use std::os::unix::ffi::OsStringExt as _;

        let arg = OsString::from_vec(vec![b'-', 255]);
        assert_eq!(
            parse([arg.clone()]),
            Err(InvalidArgument::UnknownOption(arg.clone()))
        );
        assert_eq!(
            parse(["--".into(), arg.clone()]),
            Ok(Command::View(vec![PathBuf::from(arg)]))
        );
    }
}
