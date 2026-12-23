//! Discover the whole file suite before applying Cargo or nextest filters.

mod suite;

use std::{path::Path, process::ExitCode};

use libtest_mimic::{Arguments, Trial};

/// Fail discovery even on a filtered run so a broken case cannot disappear.
fn main() -> ExitCode {
    let args = Arguments::from_args();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("suite/files");
    let cases = match suite::discover(&root) {
        Ok(cases) => cases,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::FAILURE;
        }
    };
    let trials = cases
        .into_iter()
        .map(|case| Trial::test(case.name.clone(), move || case.run().map_err(Into::into)))
        .collect();
    libtest_mimic::run(&args, trials).exit_code()
}
