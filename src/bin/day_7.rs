use advent_of_code_2024::Result;
use itertools::Itertools;

fn main() -> Result<()> {
	let input = std::fs::read_to_string(concat!("inputs/", env!("CARGO_BIN_NAME"), ".txt"))?;
	println!("Part 1: {}", part_1(&input)?);
	println!("Part 2: {}", part_2(&input)?);
	Ok(())
}

fn part_1(input: &str) -> Result<i64> {
	let mut sum = 0;

	for line in input.lines() {
		let (test_val, numbers) = line.split(":").next_tuple().unwrap();
		let test_val = test_val.parse::<i64>()?;
		let numbers: Vec<i64> = numbers
			.split(" ")
			.filter_map(|n| n.parse::<i64>().ok())
			.collect();

		for v in (0..(numbers.len() - 1))
			.map(|_| ['+', '*'])
			.multi_cartesian_product()
		{
			let mut test_sum = numbers[0];
			for (n, op) in numbers[1..].into_iter().zip(v) {
				match op {
					'+' => test_sum += n,
					'*' => test_sum *= n,
					x => panic!("{x}"),
				}
			}
			if test_val == test_sum {
				sum += test_val;
				break;
			}
		}
	}

	Ok(sum)
}

fn part_2(input: &str) -> Result<i64> {
	let mut sum = 0;

	for line in input.lines() {
		let (test_val, numbers) = line.split(":").next_tuple().unwrap();
		let test_val = test_val.parse::<i64>()?;
		let numbers: Vec<i64> = numbers
			.split(" ")
			.filter_map(|n| n.parse::<i64>().ok())
			.collect();

		for v in (0..(numbers.len() - 1))
			.map(|_| ['+', '*', '|'])
			.multi_cartesian_product()
		{
			let mut test_sum = numbers[0];
			for (n, op) in numbers[1..].into_iter().zip(v) {
				match op {
					'+' => test_sum += n,
					'*' => test_sum *= n,
					'|' => test_sum = format!("{test_sum}{n}").parse()?,
					x => panic!("{x}"),
				}
			}
			if test_val == test_sum {
				sum += test_val;
				break;
			}
		}
	}

	Ok(sum)
}

#[cfg(test)]
mod tests {
	use super::*;

	const INPUT: &str = "190: 10 19
3267: 81 40 27
83: 17 5
156: 15 6
7290: 6 8 6 15
161011: 16 10 13
192: 17 8 14
21037: 9 7 18 13
292: 11 6 16 20";

	#[test]
	fn part_1_t1() {
		let expected = 3749;
		let result = part_1(INPUT).unwrap();
		assert_eq!(result, expected);
	}

	#[test]
	fn part_2_t1() {
		let expected = 11387;
		let result = part_2(INPUT).unwrap();
		assert_eq!(result, expected);
	}
}
