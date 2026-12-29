use itertools::Itertools;

fn day02_part2(input: &str) -> usize {
    let mut answer = 0usize;
    let ranges: Vec<&str> = input.trim().split(',').collect();

    for range in ranges {
        let ends: Vec<&str> = range.split('-').collect();
        let start = ends[0].parse::<usize>().unwrap();
        let end = ends[1].parse::<usize>().unwrap();

        for n in start..=end {
            for i in 2..=(n.ilog10() + 1) {
                if is_repeat(n, i) {
                    answer += n;
                    break;
                }
            }
        }
    }

    answer
}

fn day02_part1(input: &str) -> usize {
    let mut answer = 0usize;
    let ranges: Vec<&str> = input.trim().split(',').collect();

    for range in ranges {
        let ends: Vec<&str> = range.split('-').collect();
        let start = ends[0].parse::<usize>().unwrap();
        let end = ends[1].parse::<usize>().unwrap();

        for n in start..=end {
            if is_repeat(n, 2) {
                answer += n;
            }
        }
    }

    answer
}

fn is_repeat(n: usize, count: u32) -> bool {
    let len = n.ilog10() + 1;
    let div = 10usize.pow(len / count);

    if (len < count) || !len.is_multiple_of(count) {
        return false;
    }

    chunks(n, div).all_equal()
}

fn chunks(mut n: usize, div: usize) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        (n > 0).then(|| {
            let chunk = n % div;
            n /= div;
            chunk
        })
    })
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    #[ignore = "Day02 done."]
    fn test_day02_part2() {
        let input = std::fs::read_to_string("data/day02_input.txt").unwrap();
        assert_eq!(day02_part2(&input), 58_961_152_806);
    }

    #[test]
    #[ignore = "Day02 done."]
    fn test_day02_part2_example() {
        let input = std::fs::read_to_string("data/day02_example.txt").unwrap();
        assert_eq!(day02_part2(&input), 4_174_379_265);
    }

    #[test]
    #[ignore = "Day02 done."]
    fn test_day02_part1() {
        let input = std::fs::read_to_string("data/day02_input.txt").unwrap();
        assert_eq!(day02_part1(&input), 38_310_256_125);
    }

    #[test]
    #[ignore = "Day02 done."]
    fn test_day02_part1_example() {
        let input = std::fs::read_to_string("data/day02_example.txt").unwrap();
        assert_eq!(day02_part1(&input), 1_227_775_554);
    }
}
