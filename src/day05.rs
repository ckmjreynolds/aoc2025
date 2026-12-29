use itertools::Itertools;
use wabi_tree::{OSBTreeSet, Rank};

fn day05(input: &str, check: bool) -> usize {
    let mut puzzle = parse(input);
    let mut answer = 0usize;

    // Merge adjacent or overlapping ranges.
    let mut i = 0usize;

    loop {
        if puzzle.ranges[Rank(i)].should_merge(&puzzle.ranges[Rank(i + 1)]) {
            let lower = puzzle.ranges.remove_by_rank(i).unwrap();
            let upper = puzzle.ranges.remove_by_rank(i).unwrap();
            puzzle.ranges.insert(lower.merge(&upper));
        } else {
            i += 1;
        }

        if i > puzzle.ranges.len() - 2 {
            break;
        }
    }

    if check {
        for i in puzzle.ids {
            for r in &puzzle.ranges {
                if (r.begin..=r.end).contains(&i) {
                    answer += 1;
                    break;
                }
            }
        }
    } else {
        for r in &puzzle.ranges {
            answer += r.end - r.begin + 1;
        }
    }

    answer
}

struct Puzzle {
    ranges: OSBTreeSet<Span>,
    ids: Vec<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Span {
    begin: usize,
    end: usize,
}

impl Span {
    fn should_merge(&self, next: &Span) -> bool {
        (self.begin..=self.end).contains(&next.begin) || (self.end + 1 == next.begin)
    }

    fn merge(&self, next: &Span) -> Span {
        Span { begin: self.begin, end: next.end.max(self.end) }
    }
}

fn parse(input: &str) -> Puzzle {
    let components = input.split("\n\n").collect_vec();

    let ranges = components[0]
        .split_ascii_whitespace()
        .map(|v| {
            let ranges = v.split('-').collect_vec();
            Span { begin: ranges[0].parse::<usize>().unwrap(), end: ranges[1].parse::<usize>().unwrap() }
        })
        .sorted()
        .collect_vec();

    let ids = components[1].split_ascii_whitespace().map(|v| v.parse::<usize>().unwrap()).collect_vec();

    Puzzle { ranges: OSBTreeSet::from_iter(ranges), ids }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    #[ignore = "Day05 done."]
    fn day05_part1_example() {
        let input = std::fs::read_to_string("data/day05_example.txt").unwrap();
        assert_eq!(day05(&input, true), 3);
    }

    #[test]
    #[ignore = "Day05 done."]
    fn day05_part1() {
        let input = std::fs::read_to_string("data/day05_input.txt").unwrap();
        assert_eq!(day05(&input, true), 775);
    }

    #[test]
    #[ignore = "Day05 done."]
    fn day05_part2_example() {
        let input = std::fs::read_to_string("data/day05_example.txt").unwrap();
        assert_eq!(day05(&input, false), 14);
    }

    #[test]
    #[ignore = "Day05 done."]
    fn day05_part2() {
        let input = std::fs::read_to_string("data/day05_input.txt").unwrap();
        assert_eq!(day05(&input, false), 350_684_792_662_845);
    }
}
