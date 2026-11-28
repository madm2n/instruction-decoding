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
        match value & 0b0011_1111 {
            bits if bits == Self::mov as u8 => Ok(Self::mov),
            _ => Err(()),
        }
    }
}

impl OpCode {
    fn name(self) -> &'static str {
        match self {
            Self::mov => stringify!(mov),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)] // lowercase register names on purpose: ISA mnemonics
enum Register {
    // byte registers (W = 0): 3-bit code, discriminants 0..7
    al = 0b0000,
    cl = 0b0001,
    dl = 0b0010,
    bl = 0b0011,
    ah = 0b0100,
    ch = 0b0101,
    dh = 0b0110,
    bh = 0b0111,
    // word registers (W = 1): same 3-bit code, discriminants 8..15 (W bit shifted in)
    ax = 0b1000,
    cx = 0b1001,
    dx = 0b1010,
    bx = 0b1011,
    sp = 0b1100,
    bp = 0b1101,
    si = 0b1110,
    di = 0b1111,
}

impl Register {
    fn new(code: u8, w: bool) -> Result<Self, ()> {
        let index = ((w as u8) << 3) | (code & 0b111);
        match index {
            i if i == Self::al as u8 => Ok(Self::al),
            i if i == Self::cl as u8 => Ok(Self::cl),
            i if i == Self::dl as u8 => Ok(Self::dl),
            i if i == Self::bl as u8 => Ok(Self::bl),
            i if i == Self::ah as u8 => Ok(Self::ah),
            i if i == Self::ch as u8 => Ok(Self::ch),
            i if i == Self::dh as u8 => Ok(Self::dh),
            i if i == Self::bh as u8 => Ok(Self::bh),
            i if i == Self::ax as u8 => Ok(Self::ax),
            i if i == Self::cx as u8 => Ok(Self::cx),
            i if i == Self::dx as u8 => Ok(Self::dx),
            i if i == Self::bx as u8 => Ok(Self::bx),
            i if i == Self::sp as u8 => Ok(Self::sp),
            i if i == Self::bp as u8 => Ok(Self::bp),
            i if i == Self::si as u8 => Ok(Self::si),
            i if i == Self::di as u8 => Ok(Self::di),
            _ => Err(()),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::al => stringify!(al),
            Self::cl => stringify!(cl),
            Self::dl => stringify!(dl),
            Self::bl => stringify!(bl),
            Self::ah => stringify!(ah),
            Self::ch => stringify!(ch),
            Self::dh => stringify!(dh),
            Self::bh => stringify!(bh),
            Self::ax => stringify!(ax),
            Self::cx => stringify!(cx),
            Self::dx => stringify!(dx),
            Self::bx => stringify!(bx),
            Self::sp => stringify!(sp),
            Self::bp => stringify!(bp),
            Self::si => stringify!(si),
            Self::di => stringify!(di),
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
    REG: Register,
    R_M: Register,
}

impl Instruction {
    fn parse(bytes: [u8; 2]) -> Result<Self, ()> {
        let opcode = OpCode::try_from(bytes[0] >> 2)?;
        let d = (bytes[0] & 0b0000_0010) != 0;
        let w = (bytes[0] & 0b0000_0001) != 0;
        let reg = Register::new((bytes[1] >> 3) & 0b111, w)?;
        let r_m = Register::new(bytes[1] & 0b111, w)?;
        Ok(Self {
            OPCODE: opcode,
            D: d,
            W: w,
            REG: reg,
            R_M: r_m,
        })
    }

    fn operands(&self) -> (&'static str, &'static str) {
        if self.D {
            (self.REG.name(), self.R_M.name())
        } else {
            (self.R_M.name(), self.REG.name())
        }
    }
}

impl Decoder {
    pub fn new() -> Self {
        Decoder {}
    }

    pub fn decode(&mut self, bytes: [u8; 2]) {
        match Instruction::parse(bytes) {
            Ok(inst) => match inst.OPCODE {
                OpCode::mov => {
                    let (dst, src) = inst.operands();
                    println!(
                        "{} {}, {}",
                        inst.OPCODE.name().yellow().bold(),
                        dst.cyan(),
                        src.cyan(),
                    );
                }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn mov_byte(d: bool, w: bool) -> u8 {
        ((OpCode::mov as u8) << 2) | (d as u8) << 1 | w as u8
    }

    #[test]
    fn parses_mov_fields() {
        let inst = Instruction::parse([mov_byte(false, true), 0b00_011_000]).unwrap();
        assert_eq!(inst.OPCODE, OpCode::mov);
        assert!(!inst.D);
        assert!(inst.W);
        assert_eq!(inst.REG, Register::bx);
        assert_eq!(inst.R_M, Register::ax);

        assert!(Instruction::parse([0b100011_00, 0x00]).is_err());
    }

    #[test]
    fn maps_every_register_code() {
        for (code, byte, word) in [
            (0b000, "al", "ax"),
            (0b001, "cl", "cx"),
            (0b010, "dl", "dx"),
            (0b011, "bl", "bx"),
            (0b100, "ah", "sp"),
            (0b101, "ch", "bp"),
            (0b110, "dh", "si"),
            (0b111, "bh", "di"),
        ] {
            assert_eq!(Register::new(code, false).unwrap().name(), byte);
            assert_eq!(Register::new(code, true).unwrap().name(), word);
        }
    }

    #[test]
    fn d_bit_selects_destination() {
        let modrm = 0b00_000_001;
        let inst = Instruction::parse([mov_byte(true, false), modrm]).unwrap();
        assert_eq!(inst.operands(), ("al", "cl"));

        let inst = Instruction::parse([mov_byte(false, false), modrm]).unwrap();
        assert_eq!(inst.operands(), ("cl", "al"));
    }

    #[test]
    fn decodes_known_and_unknown_without_panic() {
        let mut decoder = Decoder::new();
        decoder.decode([mov_byte(true, true), 0b00_000_001]);
        decoder.decode([0b100011_00, 0xFF]);
    }
}
