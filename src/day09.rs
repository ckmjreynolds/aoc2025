// use std::collections::HashMap;

use itertools::Itertools;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
struct Point {
    x: usize,
    y: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
struct Edge {
    pt1: Point,
    pt2: Point,
}

impl Edge {
    fn from(pts: &[&Point; 2]) -> Self {
        if pts[0].x < pts[1].x || pts[0].y < pts[1].y {
            Self { pt1: *pts[0], pt2: *pts[1] }
        } else {
            Self { pt1: *pts[1], pt2: *pts[0] }
        }
    }

    //     fn is_horizontal(&self) -> bool {
    //         self.pt1.x == self.pt2.x
    //     }
    //
    //     fn is_vertical(&self) -> bool {
    //         self.pt1.y == self.pt2.y
    //     }
}

fn day09(input: &str, filter: bool) -> usize {
    let points = parse(input);
    let edges = points.iter().circular_array_windows::<2>().map(|pts| Edge::from(&pts)).collect_vec();

    points
        .iter()
        .array_combinations()
        .filter(|[a, b]| !filter || is_inside(&edges, a, b))
        .map(|[a, b]| (a.x.abs_diff(b.x) + 1) * (a.y.abs_diff(b.y) + 1))
        .max()
        .unwrap()
}

fn is_inside(edges: &[Edge], pt1: &Point, pt2: &Point) -> bool {
    let min_x = pt1.x.min(pt2.x);
    let max_x = pt1.x.max(pt2.x);
    let min_y = pt1.y.min(pt2.y);
    let max_y = pt1.y.max(pt2.y);

    //     let rng_x = min_x + 1..=max_x - 1;
    //     let rng_y = min_y + 1..=max_y - 1;
    //
    //     // Note: edges are normalized (pt1.x/y <= pt2.x/y)
    //     for edge in edges {
    //         if edge.is_horizontal() && (rng_x.contains(&edge.pt1.x) || rng_x.contains(&edge.pt2.x)) {
    //             if rng_y.contains(&edge.pt1.y)
    //                 || rng_y.contains(&edge.pt2.y)
    //                 || (edge.pt1.y < *rng_y.start() && edge.pt2.y > *rng_y.end())
    //             {
    //                 return false;
    //             }
    //         } else if edge.is_vertical() && (rng_y.contains(&edge.pt1.y) || rng_y.contains(&edge.pt2.y)) {
    //             if rng_x.contains(&edge.pt1.x)
    //                 || rng_x.contains(&edge.pt2.x)
    //                 || (edge.pt1.x < *rng_x.start() && edge.pt2.x > *rng_x.end())
    //             {
    //                 return false;
    //             }
    //         }
    //     }
    //
    //     true

    !edges.iter().any(|edge| edge.pt1.x < max_x && edge.pt2.x > min_x && edge.pt1.y < max_y && edge.pt2.y > min_y)
}

fn parse(input: &str) -> Vec<Point> {
    input
        .split_ascii_whitespace()
        .map(|l| {
            let c: Vec<&str> = l.split(',').collect();
            Point { x: c[0].parse::<usize>().unwrap(), y: c[1].parse::<usize>().unwrap() }
        })
        .collect()
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    #[ignore = "Day09 done."]
    fn test_day09_part1_example() {
        let input = std::fs::read_to_string("data/day09_example.txt").unwrap();
        assert_eq!(day09(&input, false), 50);
    }

    #[test]
    #[ignore = "Day09 done."]
    fn test_day09_part1() {
        let input = std::fs::read_to_string("data/day09_input.txt").unwrap();
        assert_eq!(day09(&input, false), 4_743_645_488);
    }

    #[test]
    #[ignore = "Day09 done."]
    fn test_day09_part2_example() {
        let input = std::fs::read_to_string("data/day09_example.txt").unwrap();
        assert_eq!(day09(&input, true), 24);
    }

    #[test]
    #[ignore = "Day09 done."]
    fn test_day09_part2() {
        let input = std::fs::read_to_string("data/day09_input.txt").unwrap();
        assert_eq!(day09(&input, true), 1_529_011_204);
    }
}
