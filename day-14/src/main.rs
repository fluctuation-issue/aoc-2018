use std::collections::VecDeque;

fn get_digits(mut sum: u8) -> Vec<u8> {
	if sum == 0 {
		vec![0]
	} else {
		let mut result = Vec::new();
		while sum > 0 {
			result.push(sum % 10);
			sum /= 10;
		}
		result.into_iter().rev().collect()
	}
}

struct CookingElves {
	elf_positions: Vec<usize>,
	recipes: VecDeque<u8>,
}

impl CookingElves {
	fn new(recipes: &[u8]) -> Self {
		let recipes: VecDeque<u8> = recipes.iter().copied().collect();
		Self {
			elf_positions: (0..recipes.len()).collect(),
			recipes,
		}
	}

	fn cook(&mut self) {
		let combined_recipes = self
			.elf_positions
			.iter()
			.copied()
			.map(|position| self.recipes[position])
			.sum::<u8>();
		let new_recipes = get_digits(combined_recipes);
		self.recipes.extend(new_recipes);
		for elf_position in self.elf_positions.iter_mut() {
			*elf_position =
				(*elf_position + self.recipes[*elf_position] as usize + 1) % self.recipes.len();
		}
	}
}

fn part_1(recipes_needed_to_improve: usize) -> String {
	let total_recipes_needed = recipes_needed_to_improve + 10;
	let mut cooking_elves = CookingElves::new(&[3, 7]);
	while cooking_elves.recipes.len() < total_recipes_needed {
		cooking_elves.cook();
	}
	let digits = cooking_elves
		.recipes
		.iter()
		.skip(recipes_needed_to_improve)
		.take(10)
		.copied()
		.map(|digit| char::from_digit(digit as u32, 10).unwrap());
	digits.collect()
}

fn part_2(wanted_digits: &str) -> usize {
	let mut cooking_elves = CookingElves::new(&[3, 7]);
	let wanted_digits = wanted_digits
		.chars()
		.map(|character| character.to_digit(10).unwrap() as u8)
		.collect::<Vec<u8>>();
	while cooking_elves.recipes.len() < wanted_digits.len() {
		cooking_elves.cook();
	}
	let mut last_checked_position = 0;
	loop {
		for position in last_checked_position..=cooking_elves.recipes.len() - wanted_digits.len() {
			let wanted_digits_found = wanted_digits
				.iter()
				.enumerate()
				.all(|(offset, digit)| cooking_elves.recipes[position + offset] == *digit);
			if wanted_digits_found {
				return position;
			}
		}
		last_checked_position = cooking_elves.recipes.len() - wanted_digits.len();
		cooking_elves.cook();
	}
}

fn main() -> aoc_utils::Result {
	let recipes_needed_to_improve = aoc_utils::input::read_lines()?
		.next()
		.ok_or("could not read first input line")??
		.parse::<usize>()?;
	let next_recipe_scores = part_1(recipes_needed_to_improve);
	println!(
		"scores after elves improved their recipes: {}",
		aoc_utils::output::highlight(next_recipe_scores)
	);

	let found_after = part_2(&format!("{}", recipes_needed_to_improve));
	println!(
		"wanted recipe scores are found after {}",
		aoc_utils::output::highlight(found_after)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{get_digits, part_1, part_2, CookingElves};

	#[test]
	fn test_digits() {
		assert_eq!(get_digits(0), vec![0]);
		assert_eq!(get_digits(1), vec![1]);
		assert_eq!(get_digits(10), vec![1, 0]);
		assert_eq!(get_digits(255), vec![2, 5, 5]);
	}

	#[test]
	fn cook() {
		let mut cooking_elves = CookingElves::new(&[3, 7]);
		cooking_elves.cook();
		assert_eq!(cooking_elves.elf_positions, vec![0, 1]);
		assert_eq!(
			cooking_elves.recipes.iter().copied().collect::<Vec<u8>>(),
			vec![3, 7, 1, 0]
		);
		cooking_elves.cook();
		assert_eq!(cooking_elves.elf_positions, vec![4, 3]);
		assert_eq!(
			cooking_elves.recipes.iter().copied().collect::<Vec<u8>>(),
			vec![3, 7, 1, 0, 1, 0]
		);
	}

	#[test]
	fn test_part_1() {
		assert_eq!(part_1(9), String::from("5158916779"));
		assert_eq!(part_1(5), String::from("0124515891"));
		assert_eq!(part_1(18), String::from("9251071085"));
		assert_eq!(part_1(2018), String::from("5941429882"));
	}

	#[test]
	fn test_part_2() {
		assert_eq!(part_2("51589"), 9);
		assert_eq!(part_2("01245"), 5);
		assert_eq!(part_2("92510"), 18);
		assert_eq!(part_2("59414"), 2018);
	}
}
