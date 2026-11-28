use owo_colors::OwoColorize;

pub struct Decoder {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)] // `mov` on purpose: ISA mnemonics are lowercase
enum Opcode {
    mov = 0b100010,
}

impl TryFrom<u8> for Opcode {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        // `Self::mov as u8` is an expression, so it needs a guard, not a pattern.
        match value & 0b0011_1111 {
            bits if bits == Self::mov as u8 => Ok(Self::mov),
            _ => Err(()),
        }
    }
}

struct Instruction {
    bytes: [u8; 2],
    opcode: Opcode,
}

impl Instruction {
    fn parse(bytes: [u8; 2]) -> Result<Self, ()> {
        let opcode = Opcode::try_from(bytes[0] >> 2)?;
        Ok(Self { bytes, opcode })
    }
}

impl Decoder {
    pub fn new() -> Self {
        Decoder {}
    }

    pub fn decode(&mut self, bytes: [u8; 2]) {
        match Instruction::parse(bytes) {
            Ok(inst) => match inst.opcode {
                Opcode::mov => println!(
                    "{} {{}} | {}, {}",
                    "mov".yellow().bold(),
                    format!("{:08b}", inst.bytes[0]).green(),
                    format!("{:08b}", inst.bytes[1]).bright_blue(),
                ),
            },
            Err(()) => println!(
                "{} {}, {}",
                "db".red().bold(),
                format!("{:08b}", bytes[0]).green(),
                format!("{:08b}", bytes[1]).bright_blue(),
            ),
        }
    }
}
