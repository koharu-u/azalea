mod app;
mod cli;
mod images;
mod viewer;

use std::fmt;
use std::io::{self, Write as _};
use std::process::ExitCode;

fn main() -> ExitCode {
    let paths = match cli::parse(std::env::args_os().skip(1)) {
        Ok(cli::Command::View(paths)) => paths,
        Ok(cli::Command::Help) => return print_information(format_args!("{}", cli::HELP)),
        Ok(cli::Command::Version) => {
            return print_information(format_args!("azalea {}\n", env!("CARGO_PKG_VERSION")));
        }
        Err(error) => {
            eprintln!("{error}\nRun azalea --help for usage.");
            return ExitCode::from(2);
        }
    };
    let result = eframe::run_native(
        "Azalea",
        eframe::NativeOptions::default(),
        Box::new(move |_| Ok(Box::new(app::AzaleaApp::new(paths)))),
    );

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Azalea could not run.\n{error}");
            ExitCode::FAILURE
        }
    }
}

fn print_information(message: fmt::Arguments<'_>) -> ExitCode {
    let mut output = io::stdout().lock();
    match output.write_fmt(message).and_then(|()| output.flush()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Could not write Azalea output ({error}).");
            ExitCode::FAILURE
        }
    }
}
