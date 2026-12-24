use std::fs;
use std::io::{self, Read};
use std::process::ExitCode;

use fold_ir::fold::fold_module;
use fold_ir::ir::Module;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let text = match args.as_slice() {
        [] => read_stdin(),
        [path] if path == "-" => read_stdin(),
        [path] => fs::read_to_string(path),
        _ => {
            eprintln!("usage: fold-ir [FILE|-]");
            return ExitCode::from(2);
        }
    };
    let text = match text {
        Ok(text) => text,
        Err(err) => {
            eprintln!("error: {}", err);
            return ExitCode::from(1);
        }
    };
    let module = match Module::parse(&text) {
        Ok(module) => module,
        Err(err) => {
            eprintln!("error: {}", err);
            return ExitCode::from(1);
        }
    };
    let (folded, report) = fold_module(&module);
    print!("{}", folded.render());
    eprintln!(
        "folded {} instruction(s), applied {} identity rule(s)",
        report.folded, report.identities
    );
    ExitCode::SUCCESS
}

fn read_stdin() -> io::Result<String> {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf)?;
    Ok(buf)
}
