use std::collections::HashMap;

use itertools::Itertools;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
struct Point {
    x: usize,
    y: usize,
    z: usize,
}

fn day08(input: &str, mut rem: usize) -> usize {
    let mut circuits: HashMap<Point, usize> = HashMap::new();
    let boxes = parse(input);

    for [a, b] in boxes
        .iter()
        .array_combinations()
        .sorted_by_cached_key(|[a, b]| a.x.abs_diff(b.x).pow(2) + a.y.abs_diff(b.y).pow(2) + a.z.abs_diff(b.z).pow(2))
    {
        let ca = circuits.get(a).copied();
        let cb = circuits.get(b).copied();

        if ca.is_none() || cb.is_none() || ca != cb {
            if let Some(old) = ca {
                circuits.values_mut().filter(|c| **c == old).for_each(|c| *c = rem);
            }

            if let Some(old) = cb {
                circuits.values_mut().filter(|c| **c == old).for_each(|c| *c = rem);
            }

            circuits.insert(*a, rem);
            circuits.insert(*b, rem);
        }

        rem -= 1;

        if rem == 0 {
            break;
        }

        if circuits.len() == boxes.len() && circuits.values().all_equal() {
            return a.x * b.x;
        }
    }

    circuits.values().counts().into_values().sorted_unstable_by(|a, b| b.cmp(a)).take(3).product()
}

fn parse(input: &str) -> Vec<Point> {
    input
        .split_ascii_whitespace()
        .map(|l| {
            let c: Vec<&str> = l.split(',').collect();
            Point {
                x: c[0].parse::<usize>().unwrap(),
                y: c[1].parse::<usize>().unwrap(),
                z: c[2].parse::<usize>().unwrap(),
            }
        })
        .collect()
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    #[ignore = "Day08 done."]
    fn test_day08_part1_example() {
        let input = std::fs::read_to_string("data/day08_example.txt").unwrap();
        assert_eq!(day08(&input, 10), 40);
    }

    #[test]
    #[ignore = "Day08 done."]
    fn test_day08_part1() {
        let input = std::fs::read_to_string("data/day08_input.txt").unwrap();
        assert_eq!(day08(&input, 1_000), 81_536);
    }

    #[test]
    #[ignore = "Day08 done."]
    fn test_day08_part2_example() {
        let input = std::fs::read_to_string("data/day08_example.txt").unwrap();
        assert_eq!(day08(&input, 10_000), 25_272);
    }

    #[test]
    #[ignore = "Day08 done."]
    fn test_day08_part2() {
        let input = std::fs::read_to_string("data/day08_input.txt").unwrap();
        assert_eq!(day08(&input, 10_000), 7_017_750_530);
    }
}
