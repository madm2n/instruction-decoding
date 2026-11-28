use owo_colors::OwoColorize;

pub struct Decoder {}

impl Decoder {
    pub fn new() -> Self {
        Decoder {}
    }

    /// Called once per instruction by `Reader::read`. Takes `&mut self`
    /// (not `&self` or `self`) so it can keep state between instructions —
    /// which is what makes the closure wrapping it `FnMut` rather than `Fn`.
    pub fn decode(&mut self, instruction: [u8; 2]) {
        println!(
            "{} {}",
            format!("{:08b}", instruction[0]).green(),
            format!("{:08b}", instruction[1]).bright_blue(),
        );
    }
}
