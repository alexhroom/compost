use rand::Rng;
use line_index::{LineCol, LineIndex};

const WORM_LENGTH: usize = 6;

struct Worm {
    positions: [LineCol; WORM_LENGTH],
    facing: u8  // value 0-7 to indicate which way we last moved
}

impl Worm {
    fn new(start_pos: LineCol) -> Worm {
        
    }

    fn step(&mut self, text: &String, index: &LineIndex, rng: &mut impl Rng) {
        let number: u32 = rng.next_u32() & 7;

    }
}
