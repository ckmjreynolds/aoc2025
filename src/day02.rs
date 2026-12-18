fn day02_part2(_input: &str) -> usize {
    0
}

fn day02_part1(_input: &str) -> usize {
    0
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_day02_part2() {
        const INPUT: &str = include_str!("../data/day02_input.txt");
        assert_eq!(day02_part2(INPUT), 58_961_152_806);
    }

    #[test]
    fn test_day02_part2_example() {
        const INPUT: &str = include_str!("../data/day02_example.txt");
        assert_eq!(day02_part2(INPUT), 4_174_379_265);
    }

    #[test]
    fn test_day02_part1() {
        const INPUT: &str = include_str!("../data/day02_input.txt");
        assert_eq!(day02_part1(INPUT), 38_310_256_125);
    }

    #[test]
    fn test_day02_part1_example() {
        const INPUT: &str = include_str!("../data/day02_example.txt");
        assert_eq!(day02_part1(INPUT), 1_227_775_554);
    }
}
