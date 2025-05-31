use day_24::{army::Army, combat, combat_boosting_reindeer};
use std::str::FromStr;

fn parse_armies(lines: aoc_utils::input::Lines) -> aoc_utils::Result<Vec<Army>> {
	let mut result = Vec::new();
	let mut army_lines = Vec::<String>::new();
	for line in lines {
		let line = line?;
		if !line.is_empty() {
			army_lines.push(line);
		} else {
			result.push(Army::from_str(&army_lines.join("\n"))?);
			army_lines.clear();
		}
	}
	if !army_lines.is_empty() {
		result.push(Army::from_str(&army_lines.join("\n"))?);
	}
	Ok(result)
}

fn part_1(armies: &[Army]) -> usize {
	let winning_army = combat(armies).expect("this is a tie");
	eprintln!("Winner: {:?}", winning_army);
	eprintln!(
		"groups counts: {:?}",
		winning_army
			.groups()
			.iter()
			.map(|group| group.units_count())
			.collect::<Vec<_>>()
	);
	winning_army
		.groups
		.iter()
		.map(|group| group.units.count)
		.sum::<usize>()
}

fn part_2(armies: &[Army]) -> (i32, usize) {
	let (reindeer_boost, immune_system) = combat_boosting_reindeer(armies);
	(
		reindeer_boost,
		immune_system
			.groups
			.iter()
			.map(|group| group.units.count)
			.sum::<usize>(),
	)
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let armies = parse_armies(lines)?;
    eprintln!("{:#?}", armies);
	let winning_army_units_count = part_1(&armies);
	println!(
		"the winning army has {} units remaining",
		aoc_utils::output::highlight(winning_army_units_count)
	);

	let (reindeer_boost, units_left) = part_2(&armies);
	println!(
		"the reindeer must be boosted with at least {} damage, ending with {} units",
		reindeer_boost,
		aoc_utils::output::highlight(units_left)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{parse_armies, part_1, part_2};

	#[test]
	fn test_part_1() {
		aoc_utils::test::assert_solution_from_example(
			|lines| {
				let armies = parse_armies(lines)?;
				Ok(part_1(&armies))
			},
			aoc_utils::test::ExampleInputFilePath::Default,
			5216,
		)
		.expect("could not run example for part 1");
	}

	#[test]
	#[ignore]
	fn test_part_2() {
		aoc_utils::test::assert_solution_from_example(
			|lines| {
				let armies = parse_armies(lines)?;
				Ok(part_2(&armies))
			},
			aoc_utils::test::ExampleInputFilePath::Default,
			(1570, 51),
		)
		.expect("could not run example for part 2");
	}
}
