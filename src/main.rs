mod worm;
use worm::Worm;
mod utils;

use rand::rng;
use line_index::{LineCol, LineIndex};

fn main() {
    let mut soil: String = "###################################
    ###################################
    ###################################
    ###################################
    ###################################
    ###################################
    ###################################
    ###################################
    ###################################
    ###################################
    ###################################
        ".to_string();
    let index = LineIndex::new(&soil);
    let mut rng = rng();
    let worm_start = LineCol{line: 5, col: 10};

    let mut worm = Worm::new(&mut soil, &index, worm_start, 4, &mut rng);
    for _ in 0..15 {
        worm.step(&mut soil, &index, &mut rng)
    }
    println!("{soil}")
}
