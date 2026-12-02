use advent_of_code_2024::Result;
use itertools::Itertools;
use std::collections::{HashMap, HashSet};

fn main() -> Result<()> {
	let input = std::fs::read_to_string(concat!("inputs/", env!("CARGO_BIN_NAME"), ".txt"))?;
	println!("Part 1: {}", part_1(&input)?);
	println!("Part 2: {}", part_2(&input)?);
	Ok(())
}

fn part_1(input: &str) -> Result<usize> {
	let mut map: Vec<Vec<u8>> = Vec::new();
	let mut width = 0;
	for line in input.lines() {
		map.push(line.bytes().collect_vec());
		width = line.len();
	}
	let height = map.len();

	let mut antennas: HashMap<u8, Vec<(i64, i64)>> = HashMap::new();
	for j in 0..height {
		for i in 0..width {
			let c = map[j][i];
			if c == b'.' {
				continue;
			}
			antennas.entry(c).or_default().push((i as i64, j as i64));
		}
	}

	let mut antinodes = HashSet::new();

	for (_, antennas) in antennas.iter() {
		for (a1, a2) in antennas.iter().tuple_combinations() {
			let diff_1 = (a1.0 - a2.0, a1.1 - a2.1);
			let diff_2 = (a2.0 - a1.0, a2.1 - a1.1);
			let antinode_1 = (a1.0 + diff_1.0, a1.1 + diff_1.1);
			let antinode_2 = (a2.0 + diff_2.0, a2.1 + diff_2.1);

			if antinode_1.0 >= 0
				&& antinode_1.0 < width as i64
				&& antinode_1.1 >= 0
				&& antinode_1.1 < height as i64
			{
				antinodes.insert(antinode_1);
			}
			if antinode_2.0 >= 0
				&& antinode_2.0 < width as i64
				&& antinode_2.1 >= 0
				&& antinode_2.1 < height as i64
			{
				antinodes.insert(antinode_2);
			}
		}
	}

	Ok(antinodes.len())
}

fn part_2(input: &str) -> Result<usize> {
	let mut map: Vec<Vec<u8>> = Vec::new();
	let mut width = 0;
	for line in input.lines() {
		map.push(line.bytes().collect_vec());
		width = line.len();
	}
	let height = map.len();

	let mut antennas: HashMap<u8, Vec<(i64, i64)>> = HashMap::new();
	for j in 0..height {
		for i in 0..width {
			let c = map[j][i];
			if c == b'.' {
				continue;
			}
			antennas.entry(c).or_default().push((i as i64, j as i64));
		}
	}

	let mut antinodes = HashSet::new();

	for (_, antennas) in antennas.iter() {
		for (a1, a2) in antennas.iter().tuple_combinations() {
			let (mut a1, mut a2) = (*a1, *a2);
			antinodes.insert(a1);
			antinodes.insert(a2);
			let diff_1 = (a1.0 - a2.0, a1.1 - a2.1);
			let diff_2 = (a2.0 - a1.0, a2.1 - a1.1);
			loop {
				let antinode_1 = (a1.0 + diff_1.0, a1.1 + diff_1.1);
				let antinode_2 = (a2.0 + diff_2.0, a2.1 + diff_2.1);
				a1 = antinode_1;
				a2 = antinode_2;

				let mut inserted = false;
				if antinode_1.0 >= 0
					&& antinode_1.0 < width as i64
					&& antinode_1.1 >= 0
					&& antinode_1.1 < height as i64
				{
					antinodes.insert(antinode_1);
					inserted = true;
				}
				if antinode_2.0 >= 0
					&& antinode_2.0 < width as i64
					&& antinode_2.1 >= 0
					&& antinode_2.1 < height as i64
				{
					antinodes.insert(antinode_2);
					inserted = true;
				}
				if !inserted {
					break;
				}
			}
		}
	}

	Ok(antinodes.len())
}

#[cfg(test)]
mod tests {
	use super::*;

	const INPUT: &str = "............
........0...
.....0......
.......0....
....0.......
......A.....
............
............
........A...
.........A..
............
............";

	#[test]
	fn part_1_t1() {
		let expected = 14;
		let result = part_1(INPUT).unwrap();
		assert_eq!(result, expected);
	}

	// (3, 1)
	// (6, 7)
	const INPUT_2: &str = "\
..........
..........
..........
....a.....
........a.
.....a....
..........
..........
..........
..........
";

	#[test]
	fn part_1_t2() {
		let expected = 4;
		let result = part_1(INPUT_2).unwrap();
		assert_eq!(result, expected);
	}

	#[test]
	fn part_2_t1() {
		let expected = 34;
		let result = part_2(INPUT).unwrap();
		assert_eq!(result, expected);
	}

	const INPUT_3: &str = "\
T.........
...T......
.T........
..........
..........
..........
..........
..........
..........
..........
";

	#[test]
	fn part_2_t2() {
		let expected = 9;
		let result = part_2(INPUT_3).unwrap();
		assert_eq!(result, expected);
	}
}
