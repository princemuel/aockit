use std::env;
use std::io::{stderr, stdout};
use std::process::ExitCode;

use aoc::{ctx, panic};

fn main() -> ExitCode {
    panic::install_hook();
    let code = panic::guard(|| {
        let host = ctx::Host::from_process();
        aoc::run(env::args_os(), &mut stdout().lock(), &mut stderr().lock(), &host)
    });

    ExitCode::from(u8::try_from(code).unwrap_or(1))
}
