mod args;
mod decoder;
mod reader;
use owo_colors::OwoColorize;
use std::io;

fn main() {
    let args = args::Arguments::new();
    println!(
        "Decoding `{}` into machine instructions.",
        args.filepath.cyan(),
    );

    let reader = reader::Reader::new(args.filepath.clone());
    let mut decoder = decoder::Decoder::new();
    match reader.read(|instruction| decoder.decode(instruction)) {
        Ok(()) => {}
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            eprintln!(
                "{} No such file `{}`",
                "error".red().bold(),
                args.filepath.cyan(),
            );
            std::process::exit(2);
        }
        Err(err) => {
            eprintln!(
                "{} Failed to read `{}`: {err}",
                "error".red().bold(),
                args.filepath.cyan(),
            );
            std::process::exit(1);
        }
    }
}
