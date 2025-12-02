//Day 1
//The dial starts by pointing at 50.
//The actual password is the number of times the dial is left pointing at 0 after any rotation in the sequence.

pub fn solve(input: &str) {
    println!("Part 1: {}", solve_1(input));
    println!("Part 2: {}", solve_2(input));
}

pub fn solve_1(input: &str) -> i32 {
    let ops = input.split_whitespace().collect::<Vec<&str>>();
    let mut pos: i32 = 50;
    let mut count: i32 = 0;
    for i in ops {
        let d: &str = &i[0..1];
        let n: i32 = i[1..].parse::<i32>().unwrap();
        if d == "R" {
            pos = (pos + n) % 100;
        } else {
            pos = (pos - n) % 100;
            if pos < 0 {
                pos += 100;
            }
        }
        if pos == 0 {
            count += 1;
        }
    }
    count
}

pub fn solve_2(input: &str) -> i32 {
    let ops = input.split_whitespace().collect::<Vec<&str>>();
    let mut pos: i32 = 50;
    let mut count: i32 = 0;
    for i in ops {
        let d: &str = &i[0..1];
        let mut n: i32 = i[1..].parse::<i32>().unwrap();
        if d == "L" {
            n *= -1;
        }
        pos += n;

        while pos < 0 {
            count += 1;
            pos += 100;
        }

        while pos >= 100 {
            count += 1;
            pos -= 100;
        }
    }
    count
}

#[cfg(test)]
mod test {
    use super::*;

    const TEST_INPUT: &str = "L68
                            L30
                            R48
                            L5
                            R60
                            L55
                            L1
                            L99
                            R14
                            L82";

    #[test]
    fn test_part_1() {
        let result = solve_1(TEST_INPUT);
        assert_eq!(result, 3);
    }

    #[test]
    fn test_part_2() {
        let result = solve_2(TEST_INPUT);
        assert_eq!(result, 6);
    }
}
