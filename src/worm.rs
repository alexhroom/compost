use std::collections::VecDeque;

use line_index::{LineCol, LineIndex};
use rand::RngExt;

use crate::utils::replace_byte;

/// make this many attempts at a step before giving up
const N_ATTEMPTS: usize = 10;

pub struct Worm {
    positions: VecDeque<LineCol>, // current position of worm segments, from tail to head
    facing: u32,                  // value 0-7 to indicate which way we last moved
    lengthening: bool,            // whether worm is getting longer on this step
    temperature: i32              // amount worm can turn in one step 
}

impl Worm {
    pub fn new(
        text: &mut String,
        index: &LineIndex,
        start_pos: LineCol,
        worm_length: usize,
        rng: &mut impl RngExt,
    ) -> Worm {
        let mut worm = Worm {
            positions: VecDeque::new(),
            facing: rng.next_u32() & 7,
            lengthening: true,
            temperature: 1
        };
        worm.positions.push_back(start_pos);
        for _ in 0..worm_length {
            worm.step(text, index, rng)
        }
        worm.lengthening = false;
        worm
    }

    pub fn step(&mut self, text: &mut String, index: &LineIndex, rng: &mut impl RngExt) {
        for _ in 0..N_ATTEMPTS {
            // next_rotation is random change in current direction
            let next_rotation = rng.random_range(-1*self.temperature..=1*self.temperature);
            let mut next_direction = self.facing.checked_add_signed(next_rotation).unwrap_or(7);
            if next_direction > 7 {
                next_direction = 0
            }
            let next_point = get_direction(next_direction, self.positions.back().unwrap());

            // check next move is valid and doesn't self-intersect the worm
            if !self.positions.contains(&next_point) {
                let offset = index.offset(next_point);
                if let Some(new_head) = offset {
                    let new_head_loc: usize = new_head.into();
                    if let Some(new_head_linecol) = index.try_line_col(new_head)
                        && text.chars().nth(new_head_loc) != Some('\n')
                    {
                        self.facing = next_direction;
                        self.positions.push_back(new_head_linecol);
                        replace_byte(text, new_head.into(), '@').unwrap();
                        if !self.lengthening {
                            let old_tail = self.positions.pop_front().unwrap();
                            let tail_offset = index.offset(old_tail).unwrap();
                            replace_byte(text, tail_offset.into(), ' ').unwrap();
                        }
                        // decrease temperature as we're unstuck
                        if self.temperature > 1 {
                            self.temperature -= 1
                        }
                        break;
                    }
                }
            }
        }
        // if failed to step, increase temperature
        self.temperature += 1
    }
}

/// Get an offset in a given direction from a LineCol.
///
/// We enumerate the directions with integers 0-7 going clockwise from the north
/// so:
/// 0 1 2 3 4 5 6 7
/// ↑ ↗ → ↘ ↓ ↙ ← ↖
fn get_direction(integer: u32, from: &LineCol) -> LineCol {
    let line = from.line;
    let col = from.col;
    match integer {
        0 => LineCol {
            line: line.saturating_sub(1),
            col,
        },
        1 => LineCol {
            line: line.saturating_sub(1),
            col: col + 1,
        },
        2 => LineCol { line, col: col + 1 },
        3 => LineCol {
            line: line + 1,
            col: col + 1,
        },
        4 => LineCol {
            line: line + 1,
            col,
        },
        5 => LineCol {
            line: line.saturating_sub(1),
            col: col.saturating_sub(1),
        },
        6 => LineCol {
            line,
            col: col.saturating_sub(1),
        },
        7 => LineCol {
            line: line.saturating_sub(1),
            col: col.saturating_sub(1),
        },
        _ => panic!(),
    }
}
