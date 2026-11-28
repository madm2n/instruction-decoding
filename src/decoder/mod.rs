use owo_colors::OwoColorize;

pub struct Decoder {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)] // `mov` on purpose: ISA mnemonics are lowercase
enum OpCode {
    mov = 0b100010,
}

impl TryFrom<u8> for OpCode {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        // `Self::mov as u8` is an expression, so it needs a guard, not a pattern.
        match value & 0b0011_1111 {
            bits if bits == Self::mov as u8 => Ok(Self::mov),
            _ => Err(()),
        }
    }
}

#[derive(Debug)]
#[allow(dead_code)] // W/MOD/REG/R_M parsed from the ISA, consumed once operands decode
#[allow(non_snake_case)] // ISA field names (OPCODE, D, W, MOD, REG, R_M) on purpose
struct Instruction {
    OPCODE: OpCode,
    D: bool,
    W: bool,
    MOD: u8,
    REG: u8,
    R_M: u8,
}

impl Instruction {
    fn parse(bytes: [u8; 2]) -> Result<Self, ()> {
        let opcode = OpCode::try_from(bytes[0] >> 2)?;
        let d = (bytes[0] & 0b0000_0010) != 0;
        let w = (bytes[0] & 0b0000_0001) != 0;
        let mod_ = bytes[1] >> 6;
        let reg = (bytes[1] >> 3) & 0b111;
        let r_m = bytes[1] & 0b111;
        Ok(Self {
            OPCODE: opcode,
            D: d,
            W: w,
            MOD: mod_,
            REG: reg,
            R_M: r_m,
        })
    }
}

impl Decoder {
    pub fn new() -> Self {
        Decoder {}
    }

    pub fn decode(&mut self, bytes: [u8; 2]) {
        match Instruction::parse(bytes) {
            Ok(inst) => match inst.OPCODE {
                OpCode::mov => println!(
                    "{} {{D: {}}}, {}, {}",
                    "mov".yellow().bold(),
                    inst.D.to_string().bright_magenta(),
                    format!("{:08b}", bytes[0]).green(),
                    format!("{:08b}", bytes[1]).bright_blue(),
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
