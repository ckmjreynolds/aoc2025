use std::collections::{HashMap, VecDeque};

use itertools::Itertools;

type Graph<'a> = HashMap<&'a str, Vec<&'a str>>;

fn day11_part2(input: &str) -> usize {
    let mut explored: HashMap<String, usize> = HashMap::new();
    let mut answer = 0usize;

    let graph = parse(input);

    let dac_fft = count_paths(&mut explored, &graph, "dac", "fft");
    explored.clear();

    let fft_dac = count_paths(&mut explored, &graph, "fft", "dac");
    explored.clear();

    if dac_fft > 0 {
        let svr_dac = count_paths(&mut explored, &graph, "svr", "dac");
        explored.clear();

        let fft_out = count_paths(&mut explored, &graph, "fft", "out");
        explored.clear();

        answer += svr_dac * dac_fft * fft_out;
    }

    if fft_dac > 0 {
        let svr_fft = count_paths(&mut explored, &graph, "svr", "fft");
        explored.clear();

        let dac_out = count_paths(&mut explored, &graph, "dac", "out");
        explored.clear();

        answer += svr_fft * fft_dac * dac_out;
    }

    answer
}

fn count_paths(explored: &mut HashMap<String, usize>, graph: &Graph, cur: &str, target: &str) -> usize {
    if cur == target {
        return 1;
    }

    if explored.contains_key(cur) {
        return explored[cur];
    }

    let mut answer = 0usize;

    for next in graph.get(cur).unwrap_or(&vec![""; 0]) {
        let sub_graph = count_paths(explored, graph, next, target);
        answer += sub_graph;

        explored.insert(next.to_string(), sub_graph);
    }

    answer
}

fn day11_part1(input: &str, start: &str, end: &str) -> usize {
    let graph = parse(input);

    let mut queue: VecDeque<&str> = VecDeque::new();
    let mut answer = 0usize;

    queue.push_back(start);

    while let Some(cur) = queue.pop_front() {
        if cur == end {
            answer += 1;
            continue;
        }

        for next in graph.get(cur).unwrap_or(&vec![""; 0]) {
            queue.push_back(next);
        }
    }

    answer
}

fn parse(input: &str) -> Graph<'_> {
    let mut graph = HashMap::new();

    for line in input.lines() {
        let (from, tos) = line.split_once(':').unwrap();
        graph.insert(from, tos.split_ascii_whitespace().collect_vec());
    }

    graph
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    #[ignore = "Day11 done."]
    fn test_day11_part1_example() {
        let input = std::fs::read_to_string("data/day11_example1.txt").unwrap();
        assert_eq!(day11_part1(&input, "you", "out"), 5);
    }

    #[test]
    #[ignore = "Day11 done."]
    fn test_day11_part1() {
        let input = std::fs::read_to_string("data/day11_input.txt").unwrap();
        assert_eq!(day11_part1(&input, "you", "out"), 555);
    }

    #[test]
    #[ignore = "Day11 done."]
    fn test_day11_part2_example() {
        let input = std::fs::read_to_string("data/day11_example2.txt").unwrap();
        assert_eq!(day11_part2(&input), 2);
    }

    #[test]
    #[ignore = "Day11 done."]
    fn test_day11_part2() {
        let input = std::fs::read_to_string("data/day11_input.txt").unwrap();
        assert_eq!(day11_part2(&input), 502_447_498_690_860);
    }
}
