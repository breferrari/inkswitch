//! The program itself. What it does is in the library beside it.

use std::process::ExitCode;

use inkswitch::End;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let end = inkswitch::list()
        .and_then(|ports| inkswitch::run(&args, &ports, &mut std::io::stdin().lock(), &mut std::io::stdout()));
    match end {
        Ok(end) => ExitCode::from(end as u8),
        Err(e) => {
            eprintln!("inkswitch: {e}");
            ExitCode::from(End::Failure as u8)
        }
    }
}
