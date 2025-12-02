use std::fs;
use std::io;

mod day1;
mod day2;

fn main() -> io::Result<()> {
    let day1_contents = fs::read_to_string("./textfiles/day1.txt")?;
    day1::solve(&day1_contents);
    Ok(())
}
