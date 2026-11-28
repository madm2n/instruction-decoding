mod args;

fn main() {
    let args = args::Arguments::new();
    println!(
        "Decoding `{filename}` into machine instructions.",
        filename = args.filename,
    );
}
