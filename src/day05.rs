use itertools::Itertools;
use std::collections::HashSet;

fn day05(input: &str, mut presses: usize) -> usize {
    let mut found: HashSet<usize> = HashSet::new();
    found.insert(0);

    let buttons = input.split_ascii_whitespace().collect_vec();

    loop {
        let mut found_next = HashSet::new();

        for (acc, button) in found.iter().cartesian_product(buttons.iter()) {
            found_next.insert(*acc);

            let next: usize = match *button {
                "[7]" => acc * 10 + 7,
                "[9]" => acc * 10 + 9,
                "[*5]" => acc * 5,
                "[*9]" => acc * 9,
                "[/2]" => acc / 2,
                "[/3]" => acc / 3,
                "[0->5]" => acc.to_string().replace('0', "5").parse::<usize>().unwrap(),
                "[1->9]" => acc.to_string().replace('1', "9").parse::<usize>().unwrap(),
                "[oct]" => format!("{acc:o}").parse().unwrap(),
                "[bksp]" => acc / 10,
                _ => unreachable!(),
            };

            if next < 10000 {
                found_next.insert(next);
            }
        }

        presses -= 1;

        if found.len() == found_next.len() {
            presses = 0;
        }

        found = found_next;

        if presses == 0 {
            break;
        }
    }

    found.iter().sum()
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    #[ignore = "Day05 done."]
    fn test_day05_part1_sample() {
        const INPUT: &str = include_str!("../data/day05_example.txt");
        assert_eq!(day05(INPUT, 3), 4_268);
    }

    #[test]
    #[ignore = "Day05 done."]
    fn test_day05_part1() {
        const INPUT: &str = include_str!("../data/day05_input.txt");
        assert_eq!(day05(INPUT, 3), 25_836);
    }

    #[test]
    #[ignore = "Day05 done."]
    fn test_day05_part2_sample() {
        const INPUT: &str = include_str!("../data/day05_example.txt");
        assert_eq!(day05(INPUT, 100), 35_332_647);
    }

    #[test]
    #[ignore = "Day05 done."]
    fn test_day05_part2() {
        const INPUT: &str = include_str!("../data/day05_input.txt");
        assert_eq!(day05(INPUT, 100), 38_417_765);
    }
}
