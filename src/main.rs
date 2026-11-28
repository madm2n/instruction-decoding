mod args;
use owo_colors::OwoColorize;
use std::fs::File;
use std::io::{self, BufReader, Read};

fn main() {
    let args = args::Arguments::new();
    println!(
        "Decoding `{}` into machine instructions.",
        args.filepath.cyan(),
    );

    let file = match File::open(&args.filepath) {
        Ok(file) => file,
        Err(err) => {
            eprintln!(
                "{} Failed to open `{}`: {err}",
                "error".red().bold(),
                args.filepath.cyan()
            );
            return;
        }
    };
    let mut reader = BufReader::new(file);
    let mut instruction: [u8; 2] = [0; 2];

    loop {
        match reader.read_exact(&mut instruction) {
            Ok(()) => {
                println!(
                    "{} {}",
                    format!("{:08b}", instruction[0]).green(),
                    format!("{:08b}", instruction[1]).bright_blue(),
                );
            }
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => {
                break;
            }
            Err(e) => {
                eprintln!("{} File read error: {e}", "error".red().bold());
                std::process::exit(1);
            }
        }
    }
}
