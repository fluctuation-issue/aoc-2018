use std::collections::HashMap;

fn get_letter_occurrences(string: &str) -> HashMap<char, u32> {
	string.chars().fold(HashMap::new(), |mut acc, character| {
		match acc.get_mut(&character) {
			Some(count) => *count += 1,
			None => {
				acc.insert(character, 1);
			}
		}
		acc
	})
}

fn get_checksum<S: AsRef<str>, L: std::iter::Iterator<Item = S>>(lines: L) -> u32 {
	let (twos, threes) = lines.fold((0, 0), |acc, current| {
		let occurrences = get_letter_occurrences(current.as_ref());
		let has_exactly_two = occurrences.iter().any(|(_, occurrences)| occurrences == &2);
		let has_exactly_three = occurrences.iter().any(|(_, occurrences)| occurrences == &3);
		(
			acc.0 + if has_exactly_two { 1 } else { 0 },
			acc.1 + if has_exactly_three { 1 } else { 0 },
		)
	});
	twos * threes
}

fn have_one_letter_difference(a: &str, b: &str) -> bool {
	let differences_count = a
		.chars()
		.zip(b.chars())
		.filter(|(a, b)| a != b)
		.take(2)
		.count();
	differences_count == 1
}

fn get_common_letters<S: AsRef<str>, L: std::iter::Iterator<Item = S>>(lines: L) -> String {
	let lines = lines.collect::<Vec<_>>();
	for (i, line_a) in lines.iter().enumerate() {
		for line_b in lines[i + 1..].iter() {
			if have_one_letter_difference(line_a.as_ref(), line_b.as_ref()) {
				return line_a
					.as_ref()
					.chars()
					.zip(line_b.as_ref().chars())
					.filter_map(|(a, b)| if a != b { None } else { Some(a) })
					.collect();
			}
		}
	}
	panic!("did not find common letters");
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines_to_vec()?;
	let checksum = get_checksum(lines.iter());
	println!("checksum is: {}", aoc_utils::output::highlight(checksum));

	let common_letters = get_common_letters(lines.iter());
	println!(
		"common letter: {}",
		aoc_utils::output::highlight(common_letters)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{get_checksum, get_common_letters};

	#[test]
	fn test_get_checksum() {
		aoc_utils::test::assert_solution_from_example(
			|lines| {
				let lines = lines
					.map(|line| Ok(line?))
					.collect::<aoc_utils::Result<Vec<_>>>()?;
				Ok(get_checksum(lines.iter()))
			},
			aoc_utils::test::ExampleInputFilePath::Version(1),
			12,
		)
		.expect("could not run example 1");
	}

	#[test]
	fn test_get_common_letters() {
		aoc_utils::test::assert_solution_from_example(
			|lines| {
				let lines = lines
					.map(|line| Ok(line?))
					.collect::<aoc_utils::Result<Vec<_>>>()?;
				Ok(get_common_letters(lines.iter()))
			},
			aoc_utils::test::ExampleInputFilePath::Version(2),
			String::from("fgij"),
		)
		.expect("could not run example 2");
	}
}
