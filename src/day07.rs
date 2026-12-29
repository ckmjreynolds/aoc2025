use std::collections::{HashMap, HashSet};

use itertools::Itertools;

fn day07_part2(input: &str) -> usize {
    let puzzle: Vec<Vec<u8>> = input.lines().map(|l| l.bytes().collect_vec()).collect_vec();
    let (sy, sx) = (0, puzzle[0].iter().position(|&b| b == b'S').unwrap());

    let mut explored: HashMap<(usize, usize), usize> = HashMap::new();
    count_paths(&mut explored, &puzzle, sy, sx)
}

fn count_paths(explored: &mut HashMap<(usize, usize), usize>, puzzle: &Vec<Vec<u8>>, y: usize, x: usize) -> usize {
    for y in y..puzzle.len() {
        if explored.contains_key(&(y, x)) {
            return explored[&(y, x)];
        } else if puzzle[y][x] == b'^' {
            let left = count_paths(explored, puzzle, y, x - 1);
            let right = count_paths(explored, puzzle, y, x + 1);

            explored.insert((y, x - 1), left);
            explored.insert((y, x + 1), right);

            return left + right;
        }
    }

    1
}

fn day07_part1(input: &str) -> usize {
    let puzzle: Vec<Vec<u8>> = input.lines().map(|l| l.bytes().collect_vec()).collect_vec();
    let (sy, sx) = (0, puzzle[0].iter().position(|&b| b == b'S').unwrap());

    let mut explored: HashSet<(usize, usize)> = HashSet::new();
    count_splits(&mut explored, &puzzle, sy, sx)
}

fn count_splits(explored: &mut HashSet<(usize, usize)>, puzzle: &Vec<Vec<u8>>, y: usize, x: usize) -> usize {
    for y in y..puzzle.len() {
        if !explored.insert((y, x)) {
            return 0;
        } else if puzzle[y][x] == b'^' {
            return count_splits(explored, puzzle, y, x - 1) + count_splits(explored, puzzle, y, x + 1) + 1;
        }
    }

    0
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    #[ignore = "Day07 done."]
    fn test_day07_part1_example() {
        let input = std::fs::read_to_string("data/day07_example.txt").unwrap();
        assert_eq!(day07_part1(&input), 21);
    }

    #[test]
    #[ignore = "Day07 done."]
    fn test_day07_part1() {
        let input = std::fs::read_to_string("data/day07_input.txt").unwrap();
        assert_eq!(day07_part1(&input), 1_622);
    }

    #[test]
    #[ignore = "Day07 done."]
    fn test_day07_part2_example() {
        let input = std::fs::read_to_string("data/day07_example.txt").unwrap();
        assert_eq!(day07_part2(&input), 40);
    }

    #[test]
    #[ignore = "Day07 done."]
    fn test_day07_part2() {
        let input = std::fs::read_to_string("data/day07_input.txt").unwrap();
        assert_eq!(day07_part2(&input), 10_357_305_916_520);
    }
}
