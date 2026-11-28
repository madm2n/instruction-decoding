mod args;

fn main() {
    let args = args::Arguments::new();
    println!("The file is {}", args.filename);
}
