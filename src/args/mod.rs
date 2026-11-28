use clap::Parser;

/// Decodes machine instructions
#[derive(Parser)]
#[command(name = "decoder", version, about)]
pub struct Arguments {
    /// Path to the binary to decode
    #[arg(value_name = "FILE")]
    pub filename: String,
}

impl Arguments {
    pub fn new() -> Self {
        Self::parse()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_filename() {
        let args = Arguments::try_parse_from(["decoder", "data.bin"]).unwrap();
        assert_eq!(args.filename, "data.bin");
    }

    #[test]
    fn missing_filename_is_an_error() {
        let res = Arguments::try_parse_from(["decoder"]);
        assert!(res.is_err());
    }

    #[test]
    fn extra_positional_is_an_error() {
        let res = Arguments::try_parse_from(["decoder", "a.txt", "b.txt"]);
        assert!(res.is_err());
    }
}
