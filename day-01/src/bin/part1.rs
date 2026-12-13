mod shared;
use shared::{InstructionSet, PUZZLE_INPUT};

fn main() {
    let inp: InstructionSet = PUZZLE_INPUT.into();
    let out = inp.common_product(3);
    println!("{out:?}");
}
