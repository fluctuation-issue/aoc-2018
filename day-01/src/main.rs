use std::collections::HashSet;

fn apply_frequency_changes(changes: &[i32]) -> i32 {
	changes.iter().sum()
}

fn get_first_frequency_reached_twice(changes: &[i32]) -> i32 {
	let mut frequency = 0;
	let mut reached_frequencies = HashSet::new();
	let mut change_index = 0;
	while !reached_frequencies.contains(&frequency) {
		reached_frequencies.insert(frequency);
		frequency += changes[change_index];
		change_index += 1;
		if change_index + 1 > changes.len() {
			change_index = 0;
		}
	}
	frequency
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let frequency_changes = lines
		.map(|line| Ok(line?.parse::<i32>()?))
		.collect::<aoc_utils::Result<Vec<i32>>>()?;
	let resulting_frequency = apply_frequency_changes(&frequency_changes);
	println!(
		"after applying all changes, the resulting frequency is: {}.",
		aoc_utils::output::highlight(resulting_frequency)
	);

	let first_frequency_reached_twice = get_first_frequency_reached_twice(&frequency_changes);
	println!(
		"the first frequency reached twice is: {}.",
		aoc_utils::output::highlight(first_frequency_reached_twice)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::get_first_frequency_reached_twice;

	#[test]
	fn test_first_frequency_reached_twice() {
		assert_eq!(get_first_frequency_reached_twice(&vec![1, -1]), 0);
		assert_eq!(
			get_first_frequency_reached_twice(&vec![3, 3, 4, -2, -4]),
			10
		);
		assert_eq!(get_first_frequency_reached_twice(&vec![-6, 3, 8, 5, -6]), 5);
		assert_eq!(
			get_first_frequency_reached_twice(&vec![7, 7, -2, -7, -4]),
			14
		);
	}
}
