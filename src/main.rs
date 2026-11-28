mod args;

fn main() {
    let args = args::Arguments::new();
    println!("Decoding {}", args.filename);
}
