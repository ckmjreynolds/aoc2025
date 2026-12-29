use std::collections::{HashMap, VecDeque};

use itertools::Itertools;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
struct Puzzle {
    target_lights: Vec<bool>,
    target_joltage: State,
    buttons: Vec<Vec<bool>>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
struct State(Vec<usize>);

impl State {
    fn target(&self, buttons: &Vec<Vec<bool>>) -> Option<(usize, &usize)> {
        self.0
            .iter()
            .enumerate()
            .filter(|&(_, &v)| v > 0)
            .min_by_key(|&(i, &v)| splits(v, live_buttons(buttons, self, i)))
    }
}

fn day10_part2(input: &str) -> usize {
    let mut answer = 0usize;

    for puzzle in input.lines().map(parse).collect_vec() {
        let target = State(vec![0usize; puzzle.target_joltage.0.len()]);

        // Perform a BFS (with pruning) to find the shortest path to the target.
        let mut explored: HashMap<State, usize> = HashMap::new();
        let mut queue: VecDeque<State> = VecDeque::new();

        explored.insert(puzzle.target_joltage.clone(), 0);
        queue.push_back(puzzle.target_joltage.clone());

        while let Some(state) = queue.pop_back() {
            let depth = explored[&state];
            let best = explored.get(&target).copied().unwrap_or(usize::MAX);
            let at_least = state.0.iter().max().unwrap(); // fewest presses still needed

            if depth + at_least >= best {
                continue;
            }

            // We pick next target (the next one we're driving to zero).
            let Some((idx, &joltage)) = state.target(&puzzle.buttons) else {
                continue;
            };

            // For each combination of button presses that satisfy this joltage requirement.
            for presses in puzzle
                .buttons
                .iter()
                .filter(|b| b[idx] && b.iter().zip(&state.0).all(|(&on, &v)| !on || v > 0))
                .combinations_with_replacement(joltage)
            {
                // Generate the new state based on the presses.
                let Some(tmp) = apply(&state, &presses) else {
                    continue;
                };

                let depth = joltage + explored[&state];
                let at_least = tmp.0.iter().max().unwrap();

                if depth + at_least < best && *explored.get(&tmp).unwrap_or(&usize::MAX) > depth {
                    explored.insert(tmp.clone(), depth);
                    queue.push_back(tmp.clone());
                }
            }
        }

        answer += explored[&target];
    }

    answer
}

fn apply(state: &State, presses: &[&Vec<bool>]) -> Option<State> {
    let mut state = state.clone();

    for press in presses {
        for (joltage, &on) in state.0.iter_mut().zip(press.iter()) {
            *joltage = joltage.checked_sub(usize::from(on))?;
        }
    }

    Some(state)
}

fn live_buttons(buttons: &Vec<Vec<bool>>, state: &State, idx: usize) -> usize {
    buttons.iter().filter(|b| b[idx] && b.iter().zip(&state.0).all(|(&on, &v)| !on || v > 0)).count()
}

fn splits(j: usize, k: usize) -> u128 {
    if k == 0 {
        return 0;
    }
    (1..k).fold(1, |acc, i| acc * (j + i) as u128 / i as u128)
}

fn day10_part1(input: &str) -> usize {
    let mut answer = 0usize;

    for puzzle in input.lines().map(parse).collect_vec() {
        let target = puzzle.target_lights.iter().map(|v| (*v).into()).collect_vec();

        // Perform a BFS (with pruning) to find the shortest path to the target.
        let mut explored: HashMap<Vec<usize>, usize> = HashMap::new();
        let mut queue: VecDeque<Vec<usize>> = VecDeque::new();

        explored.insert(vec![0usize; target.len()], 0);
        queue.push_back(vec![0usize; target.len()]);

        'outer: while let Some(state) = queue.pop_front() {
            for button in &puzzle.buttons {
                let mut tmp = state.iter().zip(button.iter()).map(|(s, b)| s + usize::from(*b)).collect_vec();
                let depth = 1 + explored[&state];

                tmp = tmp.iter_mut().map(|v| *v % 2).collect_vec();

                if tmp == target {
                    answer += depth;
                    break 'outer;
                }

                // Don't revisit previously visited states.
                if !explored.contains_key(&tmp) {
                    explored.insert(tmp.clone(), depth);
                    queue.push_back(tmp.clone());
                }
            }
        }
    }

    answer
}

fn parse(line: &str) -> Puzzle {
    let (lights, rest) = line.split_once(' ').unwrap();
    let (buttons, joltages) = rest.rsplit_once(' ').unwrap();
    let len = lights.len() - 2;

    let lights = lights[1..lights.len() - 1].bytes().map(|c| c == b'#').collect_vec();
    let joltages = State(joltages[1..joltages.len() - 1].split(',').map(|s| s.parse::<usize>().unwrap()).collect_vec());

    let mut d: Vec<Vec<bool>> = Vec::new();

    for button in buttons.split_ascii_whitespace() {
        d.push(vec![false; len]);
        for wire in button[1..button.len() - 1].split(',') {
            d.last_mut().unwrap()[wire.parse::<usize>().unwrap()] = true;
        }
    }

    Puzzle { target_lights: lights, target_joltage: joltages, buttons: d }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    #[ignore = "Day10 done."]
    fn test_day10_part1_example() {
        let input = std::fs::read_to_string("data/day10_example.txt").unwrap();
        assert_eq!(day10_part1(&input), 7);
    }

    #[test]
    #[ignore = "Day10 done."]
    fn test_day10_part1() {
        let input = std::fs::read_to_string("data/day10_input.txt").unwrap();
        assert_eq!(day10_part1(&input), 571);
    }

    #[test]
    #[ignore = "Day10 done."]
    fn test_day10_part2_example() {
        let input = std::fs::read_to_string("data/day10_example.txt").unwrap();
        assert_eq!(day10_part2(&input), 33);
    }

    #[test]
    #[ignore = "Day10 done."]
    fn test_day10_part2() {
        let input = std::fs::read_to_string("data/day10_input.txt").unwrap();
        assert_eq!(day10_part2(&input), 20_869);
    }
}
