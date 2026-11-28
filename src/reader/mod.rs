use std::fs::File;
use std::io::{self, BufReader, Read};

pub struct Reader {
    filepath: String,
}

impl Reader {
    pub fn new(filepath: String) -> Self {
        Self { filepath }
    }

    /// Reads 2-byte instructions from the file and passes each one to
    /// `on_instruction` until the file is exhausted.
    pub fn read<F>(&self, mut on_instruction: F) -> io::Result<()>
    where
        F: FnMut([u8; 2]),
    {
        let file = File::open(&self.filepath)?;
        let mut reader = BufReader::new(file);
        let mut instruction: [u8; 2] = [0; 2];
        let mut filled = 0;

        loop {
            // Read into only the not-yet-filled part of the buffer. `Ok(0)`
            // means EOF, so we know exactly where the file ended relative
            // to an instruction boundary — something `read_exact` would
            // hide by consuming the partial bytes into an error.
            match reader.read(&mut instruction[filled..]) {
                Ok(0) if filled > 0 => {
                    return Err(io::Error::other(format!(
                        "`{}` has a trailing partial instruction (odd file size)",
                        self.filepath
                    )));
                }
                Ok(0) => break,
                Ok(n) => {
                    filled += n;
                    if filled == instruction.len() {
                        on_instruction(instruction);
                        filled = 0;
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Creates a temp file with the given bytes, returns its path.
    /// Caller-flavored simplicity: one file per test, removed at the end.
    fn temp_file(name: &str, bytes: &[u8]) -> String {
        let path = std::env::temp_dir().join(format!("reader_test_{name}.bin"));
        std::fs::write(&path, bytes).unwrap();
        path.to_str().unwrap().to_owned()
    }

    #[test]
    fn reads_whole_instructions() {
        let path = temp_file("basic", &[0x90, 0x90, 0xAB, 0xCD]);
        let reader = Reader::new(path.clone());

        let mut got = Vec::new();
        let result = reader.read(|instruction| got.push(instruction));

        assert!(result.is_ok());
        assert_eq!(got, vec![[0x90, 0x90], [0xAB, 0xCD]]);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn empty_file_yields_nothing() {
        let path = temp_file("empty", &[]);
        let reader = Reader::new(path.clone());

        let mut count = 0;
        let result = reader.read(|_| count += 1);

        assert!(result.is_ok());
        assert_eq!(count, 0);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn odd_size_is_an_error() {
        let path = temp_file("odd", &[0x90, 0x90, 0x11]);
        let reader = Reader::new(path.clone());

        let mut count = 0;
        let result = reader.read(|_| count += 1);

        // Complete instructions before the stray byte are still delivered.
        assert_eq!(count, 1);
        let err = result.unwrap_err();
        assert!(err.to_string().contains("trailing partial instruction"));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn missing_file_is_not_found() {
        let reader = Reader::new("/definitely/not/a/real/file.bin".to_owned());

        let result = reader.read(|_| panic!("callback should not be called"));

        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn callback_is_called_once_per_instruction() {
        let path = temp_file("count", &[0; 10]);
        let reader = Reader::new(path.clone());

        let mut count = 0;
        reader.read(|_| count += 1).unwrap();

        assert_eq!(count, 5);
        std::fs::remove_file(path).unwrap();
    }
}
