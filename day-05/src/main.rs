use std::collections::HashSet;

fn react_polymer(polymer: &mut String) {
	let characters = polymer.chars().collect::<Vec<char>>();
	for i in 0..characters.len() - 1 {
		let before = characters[i];
		let after = characters[i + 1];
		if before.to_lowercase().collect::<String>() == after.to_lowercase().collect::<String>()
			&& before != after
		{
			*polymer = characters[..i]
				.iter()
				.copied()
				.chain(characters[i + 2..].iter().copied())
				.collect();
			return;
		}
	}
}

fn fully_react_polymer(polymer: &str) -> String {
	let mut result = String::from(polymer);
	while {
		let mut new_polymer = result.clone();
		react_polymer(&mut new_polymer);
		let is_unchanged = result == new_polymer;
		result = new_polymer;
		!is_unchanged
	} {}
	result
}

fn get_shortest_polymer_length(polymer: &str) -> usize {
	let units = polymer.to_lowercase().chars().collect::<HashSet<char>>();
	let polymers = units.iter().map(|unit_to_remove| {
		let polymer_with_units_removed = polymer
			.chars()
			.filter(|character| {
				character.to_lowercase().collect::<String>() != String::from(*unit_to_remove)
			})
			.collect::<String>();
		fully_react_polymer(&polymer_with_units_removed)
	});
	polymers
		.map(|polymer| polymer.len())
		.min()
		.expect("did not find shortest polymer")
}

fn main() -> aoc_utils::Result {
	let polymer = aoc_utils::input::read_lines()?
		.next()
		.ok_or("could not get the first line")??;

	let fully_reacted_polymer = fully_react_polymer(&polymer);
	let units_count_in_fully_reacted_polymer = fully_reacted_polymer.len();
	println!(
		"units count in fully reacted polymer: {}",
		aoc_utils::output::highlight(units_count_in_fully_reacted_polymer)
	);

	let shortest_polymer_length = get_shortest_polymer_length(&fully_reacted_polymer);
	println!(
		"length of the shortest polymer: {}",
		aoc_utils::output::highlight(shortest_polymer_length)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{fully_react_polymer, get_shortest_polymer_length, react_polymer};

	#[test]
	fn test_react_polymer() {
		let mut polymer = String::from("dabAcCaCBAcCcaDA");
		react_polymer(&mut polymer);
		assert_eq!(polymer, String::from("dabAaCBAcCcaDA"));
	}

	#[test]
	fn test_fully_react_polymer() {
		assert_eq!(
			fully_react_polymer("dabAcCaCBAcCcaDA"),
			String::from("dabCBAcaDA")
		);
	}

	#[test]
	fn test_get_shortest_polymer_length() {
		assert_eq!(get_shortest_polymer_length("dabAcCaCBAcCcaDA"), 4);
	}
}
