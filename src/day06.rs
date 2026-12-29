fn day06(input: &str, cephalopod: bool) -> usize {
    let rpn = parse(input, cephalopod);
    let mut stack: Vec<usize> = Vec::new();

    // println!("{rpn:?}");

    for op in &rpn {
        // println!("{stack:?}");

        let op = op.as_str();

        match op {
            "*" => {
                let lhs = stack.pop().unwrap();
                let rhs = stack.pop().unwrap();

                stack.push(lhs * rhs);
            }
            "+" => {
                let lhs = stack.pop().unwrap();
                let rhs = stack.pop().unwrap();

                stack.push(lhs + rhs);
            }
            _ => {
                stack.push(op.parse::<usize>().unwrap());
            }
        }
    }

    stack.pop().unwrap()
}

fn parse(input: &str, cephalopod: bool) -> Vec<String> {
    let mut rpn: Vec<String> = Vec::new();
    let grid: Vec<Vec<&str>>;

    let rows: Vec<&str> = input.lines().collect();

    if let Some((ops, numbers)) = rows.split_last() {
        let ops: Vec<&str> = ops.split_ascii_whitespace().collect();

        if cephalopod {
            let width = rows.iter().map(|row| row.len()).max().unwrap_or(0);
            let columns: Vec<String> = (0..width)
                .rev()
                .map(|x| numbers.iter().map(|row| row.as_bytes().get(x).map_or(' ', |&b| char::from(b))).collect())
                .collect();

            grid = columns
                .split(|col| col.trim().is_empty())
                .map(|group| group.iter().map(|col| col.trim()).collect())
                .collect();

            for y in 0..grid.len() {
                for item in grid[y].iter().take(grid[y].len()) {
                    rpn.push(item.to_string());
                }

                for _ in 0..grid[y].len() - 1 {
                    rpn.push(ops[grid.len() - 1 - y].to_string());
                }
            }

            for _ in 0..grid.len() - 1 {
                rpn.push("+".to_string());
            }
        } else {
            grid = numbers.iter().map(|row| row.split_whitespace().collect()).collect();

            for x in 0..grid[0].len() {
                for row in &grid {
                    rpn.push(row[x].to_string());
                }

                for _ in 0..grid.len() - 1 {
                    rpn.push(ops[x].to_string());
                }
            }

            for _ in 0..grid[0].len() - 1 {
                rpn.push("+".to_string());
            }
        }
    } else {
        unreachable!()
    }

    rpn
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    #[ignore = "Day06 done."]
    fn test_day06_part1_example() {
        let input = std::fs::read_to_string("data/day06_example.txt").unwrap();
        assert_eq!(day06(&input, false), 4_277_556);
    }

    #[test]
    #[ignore = "Day06 done."]
    fn test_day06_part1() {
        let input = std::fs::read_to_string("data/day06_input.txt").unwrap();
        assert_eq!(day06(&input, false), 7_644_505_810_277);
    }

    #[test]
    #[ignore = "Day06 done."]
    fn test_day06_part2_example() {
        let input = std::fs::read_to_string("data/day06_example.txt").unwrap();
        assert_eq!(day06(&input, true), 3_263_827);
    }

    #[test]
    #[ignore = "Day06 done."]
    fn test_day06_part2() {
        let input = std::fs::read_to_string("data/day06_input.txt").unwrap();
        assert_eq!(day06(&input, true), 12_841_228_084_455);
    }
}
