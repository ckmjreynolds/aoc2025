use std::fmt::Display;

use itertools::Itertools;

fn day12(input: &str) -> usize {
    let components = input.split("\n\n").collect_vec();

    let gifts = components[..6].iter().map(|l| Gift::parse(l)).collect_vec();
    let regions = components[6].lines().map(Region::parse).collect_vec();

    let mut answer = 0usize;

    for mut region in regions {
        // If the gifts take up more room than the region, there's no point trying.
        if gifts.iter().enumerate().map(|(i, g)| region.target[i] * g.bitmaps[0].count_ones() as usize).sum::<usize>()
            < region.rows * region.cols
        {
            // Conversely if there are enough 3x3 blocks to fit all of the pieces, we know they fit.
            if (region.cols / 3) * (region.rows / 3) >= region.target.iter().sum() || solve(&gifts, &mut region) {
                answer += 1;
            }
        }
    }

    answer
}

fn solve(gifts: &[Gift], region: &mut Region) -> bool {
    let Some(g) = region.target.iter().position(|&t| t > 0) else {
        return true;
    };

    for r in 0..gifts[g].bitmaps.len() {
        for y in 0..=region.rows - Gift::ROWS {
            for x in 0..=region.cols - Gift::COLS {
                if can_place(gifts, region, gifts[g].id, r, y, x) {
                    // Apply the gift at this rotation to this location in the region.
                    place(gifts, region, g, r, y, x);
                    region.target[g] -= 1;

                    if solve(gifts, region) {
                        return true;
                    }

                    // Remove the gift at this rotation to this location in the region.
                    place(gifts, region, g, r, y, x);
                    region.target[g] += 1;
                }
            }
        }
    }

    false
}

fn can_place(gifts: &[Gift], region: &Region, gift: usize, rotation: usize, y: usize, x: usize) -> bool {
    if region.target[gift] == 0 {
        return false;
    }

    for i in 0..Gift::ROWS {
        for j in 0..Gift::COLS {
            if gifts[gift].get(rotation, i, j) == 1 && region.get(y + i, x + j) == 1 {
                return false;
            }
        }
    }

    true
}

fn place(gifts: &[Gift], region: &mut Region, gift: usize, rotation: usize, y: usize, x: usize) {
    for i in 0..Gift::ROWS {
        for j in 0..Gift::COLS {
            region.set(y + i, x + j, region.get(y + i, x + j) ^ u64::from(gifts[gift].get(rotation, i, j)));
        }
    }
}

// #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Region {
    bitmap: Vec<u64>,
    target: Vec<usize>,
    rows: usize,
    cols: usize,
}

impl Region {
    fn get(&self, y: usize, x: usize) -> u64 {
        self.bitmap[y] >> (63 - x) & 1
    }

    fn set(&mut self, y: usize, x: usize, value: u64) {
        let mask = 1 << (63 - x);

        if value == 0 {
            self.bitmap[y] &= !mask;
        } else {
            self.bitmap[y] |= mask;
        }
    }

    fn parse(input: &str) -> Self {
        let (dims, target) = input.split_once(':').unwrap();
        let [width, height] = dims.split('x').map(|n| n.parse::<usize>().unwrap()).collect_array().unwrap();
        let target = target.split_ascii_whitespace().map(|n| n.parse::<usize>().unwrap()).collect_vec();

        Self { bitmap: vec![0u64; height], target, rows: height, cols: width }
    }
}

impl Display for Region {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}x{}: ", self.cols, self.rows)?;

        for t in &self.target {
            write!(f, "{t} ")?;
        }

        writeln!(f)?;

        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Gift {
    bitmaps: Vec<u16>,
    id: usize,
}

impl Gift {
    const ROWS: usize = 3;
    const COLS: usize = 3;

    fn rotations(&self) -> usize {
        self.bitmaps.len()
    }

    fn get(&self, rotation: usize, y: usize, x: usize) -> u16 {
        self.bitmaps[rotation] >> (8 - (y * 3 + x)) & 1
    }

    fn set(&mut self, rotation: usize, y: usize, x: usize, value: u16) {
        let mask = 1 << (8 - (y * 3 + x));

        if value == 0 {
            self.bitmaps[rotation] &= !mask;
        } else {
            self.bitmaps[rotation] |= mask;
        }
    }

    fn parse(input: &str) -> Self {
        let input = input.replace('\n', "");
        let (id, map) = input.split_once(':').unwrap();
        let id = id.parse::<usize>().unwrap();

        let bitmaps: Vec<u16> = Vec::from([map.bytes().fold(0u16, |acc, b| (acc << 1) | u16::from(b == b'#'))]);
        let mut ret = Self { bitmaps, id };

        ret.generate_rotations();

        ret
    }

    fn generate_rotations(&mut self) {
        self.transpose_last();

        for _ in 0..3 {
            self.reverse_rows_last();
            self.transpose_last();
        }

        // Remove any duplicates.
        self.bitmaps = self.bitmaps.clone().into_iter().unique().collect_vec();
    }

    fn transpose_last(&mut self) {
        self.bitmaps.push(0);
        let to_idx = self.rotations() - 1;
        let from_idx = to_idx - 1;

        for y in 0..Self::ROWS {
            for x in 0..Self::COLS {
                self.set(to_idx, y, x, self.get(from_idx, x, y));
            }
        }
    }

    fn reverse_rows_last(&mut self) {
        self.bitmaps.push(0);
        let to_idx = self.rotations() - 1;
        let from_idx = to_idx - 1;

        for y in 0..Self::ROWS {
            for x in 0..Self::COLS {
                self.set(to_idx, Self::ROWS - y - 1, x, self.get(from_idx, y, x));
            }
        }
    }
}

impl Display for Gift {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{}:", self.id)?;

        for r in 0..self.rotations() {
            for y in 0..Self::ROWS {
                for x in 0..Self::COLS {
                    if self.get(r, y, x) == 0 {
                        write!(f, ".")?;
                    } else {
                        write!(f, "#")?;
                    }
                }
                writeln!(f)?;
            }
            writeln!(f)?;
        }

        Ok(())
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    #[ignore = "Day12 done."]
    fn test_day12_example() {
        let input = std::fs::read_to_string("data/day12_example.txt").unwrap();
        assert_eq!(day12(&input), 2);
    }

    #[test]
    #[ignore = "Day12 done."]
    fn test_day12() {
        let input = std::fs::read_to_string("data/day12_input.txt").unwrap();
        assert_eq!(day12(&input), 457);
    }
}
