fn day03_part1(input: &str) -> usize {
    input.lines().map(max_joltage::<2>).sum()
}

fn max_joltage<const N: usize>(line: &str) -> usize {
    let line: Vec<usize> = line.chars().map(|v| v.to_digit(10).unwrap() as usize).collect();
    let mut digits = [0usize; N];

    for w in line.array_windows::<N>() {
        if let Some(i) = w.iter().zip(&digits).position(|(new, best)| new > best) {
            digits[i..].copy_from_slice(&w[i..]);
        }
    }

    digits.iter().fold(0, |acc, v| acc * 10 + v)
}

fn day03_part2(input: &str) -> usize {
    input.lines().map(max_joltage::<12>).sum()
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    #[ignore = "Day03 done."]
    fn test_day03_part1_example() {
        let input = std::fs::read_to_string("data/day03_example.txt").unwrap();
        assert_eq!(day03_part1(&input), 357);
    }

    #[test]
    #[ignore = "Day03 done."]
    fn test_day03_part1() {
        let input = std::fs::read_to_string("data/day03_input.txt").unwrap();
        assert_eq!(day03_part1(&input), 17_432);
    }

    #[test]
    #[ignore = "Day03 done."]
    fn test_day03_part2_example() {
        let input = std::fs::read_to_string("data/day03_example.txt").unwrap();
        assert_eq!(day03_part2(&input), 3_121_910_778_619);
    }

    #[test]
    #[ignore = "Day03 done."]
    fn test_day03_part2() {
        let input = std::fs::read_to_string("data/day03_input.txt").unwrap();
        assert_eq!(day03_part2(&input), 173_065_202_451_341);
    }
}
