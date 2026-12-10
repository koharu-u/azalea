mod app;

use std::process::ExitCode;

fn main() -> ExitCode {
    let result = eframe::run_native(
        "Azalea",
        eframe::NativeOptions::default(),
        Box::new(|_| Ok(Box::new(app::AzaleaApp))),
    );

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Azalea could not run.\n{error}");
            ExitCode::FAILURE
        }
    }
}
