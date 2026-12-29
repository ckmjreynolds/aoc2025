fn day04(input: &str, recursive: bool) -> usize {
    let mut diagram: Vec<Vec<u8>> = input.trim().lines().map(|line| line.bytes().collect()).collect();
    let mut answer = 0usize;

    loop {
        let mut inc = 0usize;

        for y in 0..diagram.len() {
            for x in 0..diagram[0].len() {
                if is_available(&diagram, y, x, recursive) {
                    inc += 1;
                    diagram[y][x] = b'x';

                    // print_diagram(&diagram);
                }
            }
        }

        answer += inc;

        if !recursive || inc == 0 {
            break;
        }
    }

    answer
}

fn is_available(diagram: &[Vec<u8>], y: usize, x: usize, recursive: bool) -> bool {
    diagram[y][x] == b'@'
        && diagram
            .iter()
            .take(y + 2)
            .skip(y.saturating_sub(1))
            .flat_map(|row| row.iter().take(x + 2).skip(x.saturating_sub(1)))
            .filter(|&&cell| cell == b'@' || (!recursive && cell == b'x'))
            .count()
            < 5
}

// fn print_diagram(diagram: &[Vec<u8>]) {
//     for row in diagram {
//         println!("{}", String::from_utf8_lossy(row));
//     }
//     println!();
// }

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    #[ignore = "Day04 done."]
    fn test_day04_part1_example() {
        let input = std::fs::read_to_string("data/day04_example.txt").unwrap();
        assert_eq!(day04(&input, false), 13);
    }

    #[test]
    #[ignore = "Day04 done."]
    fn test_day04_part1() {
        let input = std::fs::read_to_string("data/day04_input.txt").unwrap();
        assert_eq!(day04(&input, false), 1587);
    }

    #[test]
    #[ignore = "Day04 done."]
    fn test_day04_part2_example() {
        let input = std::fs::read_to_string("data/day04_example.txt").unwrap();
        assert_eq!(day04(&input, true), 43);
    }

    #[test]
    #[ignore = "Day04 done."]
    fn test_day04_part2() {
        let input = std::fs::read_to_string("data/day04_input.txt").unwrap();
        assert_eq!(day04(&input, true), 8946);
    }
}
