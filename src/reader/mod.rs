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
