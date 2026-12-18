fn day01(input: &str, mut dial: isize, count: bool) -> usize {
    let mut answer = 0;
    dial += 1_000_000_000_000;

    for line in input.lines() {
        let turn = match line.chars().next().unwrap_or(' ') {
            'L' => -line[1..].parse::<isize>().unwrap(),
            'R' => line[1..].parse::<isize>().unwrap(),
            _ => unreachable!(),
        };

        let prev = dial;

        // Now turn the dial.
        dial += turn;

        if !count && dial % 100 == 0 {
            answer += 1;
        } else if count && turn.is_positive() {
            answer += (prev + 1..=dial).filter(|&v| v % 100 == 0).count();
        } else if count && turn.is_negative() {
            let i = (dial..prev).filter(|&v| v % 100 == 0).count();
            answer += i;
        }
    }

    answer
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    #[ignore = "Day01 done."]
    fn test_day01_part2() {
        const INPUT: &str = include_str!("../data/day01_input.txt");
        assert_eq!(day01(INPUT, 50, true), 7199);
    }

    #[test]
    #[ignore = "Day01 done."]
    fn test_day01_part2_example() {
        const INPUT: &str = include_str!("../data/day01_example.txt");
        assert_eq!(day01(INPUT, 50, true), 6);
    }

    #[test]
    #[ignore = "Day01 done."]
    fn test_day01_part1() {
        const INPUT: &str = include_str!("../data/day01_input.txt");
        assert_eq!(day01(INPUT, 50, false), 1168);
    }

    #[test]
    #[ignore = "Day01 done."]
    fn test_day01_part1_example() {
        const INPUT: &str = include_str!("../data/day01_example.txt");
        assert_eq!(day01(INPUT, 50, false), 3);
    }
}
