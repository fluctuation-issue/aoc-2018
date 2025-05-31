use std::collections::HashSet;
use std::str::FromStr;

struct Plants(HashSet<i32>);

impl Plants {
	fn from_initial_state(initial_state: &[bool]) -> Self {
		let plant_numbers = initial_state
			.iter()
			.enumerate()
			.filter_map(|(number, is_plant)| if *is_plant { Some(number as i32) } else { None })
			.collect();
		Self(plant_numbers)
	}

	fn new_generation(&mut self, rules: &[PlantRule]) {
		let mut new_plants = HashSet::new();
		let (min, max) = self.0.iter().min().zip(self.0.iter().max()).unwrap();
		for plant_number in min - 2..=max + 2 {
			if self.new_has_plant(plant_number, rules) {
				new_plants.insert(plant_number);
			}
		}
		self.0 = new_plants;
	}

	#[inline]
	fn has_plant(&self, number: i32) -> bool {
		self.0.contains(&number)
	}

	fn new_has_plant(&self, number: i32, rules: &[PlantRule]) -> bool {
		let state = (number - 2..=number + 2)
			.map(|number| self.has_plant(number))
			.collect::<Vec<bool>>();
		let rule = rules
			.iter()
			.find(|rule| rule.before == state.as_slice())
			.expect("rule not found");
		rule.after
	}
}

impl std::fmt::Display for Plants {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		let min = self.0.iter().min();
		let max = self.0.iter().max();
		if let Some((min, max)) = min.zip(max) {
			writeln!(f, "{}", min)?;
			for plant_number in *min..=*max {
				let is_plant = self.0.contains(&plant_number);
				write!(f, "{}", if is_plant { '#' } else { '.' })?;
			}
			Ok(())
		} else {
			write!(f, "no plants")
		}
	}
}

struct PlantRule {
	before: [bool; 5],
	after: bool,
}

#[derive(Debug)]
enum ParsePlantRuleError {
	InputMissing,
	OutputMissing,
	OutputInvalid,
}

impl std::fmt::Display for ParsePlantRuleError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::InputMissing => write!(f, "input is missing"),
			Self::OutputMissing => write!(f, "output is missing"),
			Self::OutputInvalid => write!(f, "output is invalid"),
		}
	}
}

impl std::error::Error for ParsePlantRuleError {}

impl std::str::FromStr for PlantRule {
	type Err = ParsePlantRuleError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		let mut components = string.split("=>").filter_map(|component| {
			let component = component.trim();
			if component.is_empty() {
				None
			} else {
				Some(component)
			}
		});
		let input_string = components.next().ok_or(Self::Err::InputMissing)?;
		let output_string = components.next().ok_or(Self::Err::OutputMissing)?;
		let mut input = [false; 5];
		for (i, character) in input_string.chars().enumerate() {
			input[i] = character == '#';
		}
		let output = match output_string {
			"#" => true,
			"." => false,
			_ => return Err(Self::Err::OutputInvalid),
		};
		Ok(Self {
			before: input,
			after: output,
		})
	}
}

fn main() -> aoc_utils::Result {
	const GENERATIONS_PART_1: usize = 20;
	const GENERATIONS_PART_2: usize = 50000000000;

	let mut lines = aoc_utils::input::read_lines()?;
	let initial_state = lines
		.next()
		.ok_or("could not read first line")??
		.strip_prefix("initial state:")
		.ok_or("did not provide initial state")?
		.trim()
		.chars()
		.map(|character| character == '#')
		.collect::<Vec<bool>>();
	lines.next();

	let plant_rules = lines
		.map(|line| Ok(PlantRule::from_str(&line?)?))
		.collect::<aoc_utils::Result<Vec<PlantRule>>>()?;
	let mut plants = Plants::from_initial_state(&initial_state);

	for _ in 0..GENERATIONS_PART_1 {
		plants.new_generation(&plant_rules);
	}
	let plant_pots_sum = plants.0.iter().sum::<i32>();
	println!(
		"after {} generations plant sum is: {}",
		GENERATIONS_PART_1,
		aoc_utils::output::highlight(plant_pots_sum)
	);

	let mut converging_generation = 0;
	let mut previous_state = (0i32, Vec::new());
	let mut previous_min_diff = 0;
	for generation in GENERATIONS_PART_1 + 1..=GENERATIONS_PART_2 {
		plants.new_generation(&plant_rules);

		let min = plants.0.iter().min().unwrap();
		let current_min_diff = min - previous_state.0;
		let mut current_spread = plants
			.0
			.iter()
			.map(|number| number - min)
			.collect::<Vec<i32>>();
		current_spread.sort_unstable();
		let current_state = (*min, current_spread);
		let is_converging =
			previous_state.1 == current_state.1 && current_min_diff == previous_min_diff;

		previous_state = current_state;
		previous_min_diff = current_min_diff;
		if is_converging {
			converging_generation = generation;
			break;
		}
	}

	println!(
		"did converge at generation: {} / previous min: {} / min diff: {} / previous spread: {:?} / spread sum: {} / previous gen sum: {}",
		converging_generation,
		previous_state.0,
		previous_min_diff,
		previous_state.1,
		previous_state.1.iter().sum::<i32>(),
		previous_state
			.1
			.iter()
			.map(|n| n + previous_state.0)
			.sum::<i32>(),
	);

	let final_min = (GENERATIONS_PART_2 - converging_generation) as i64 + previous_state.0 as i64;
	let final_sum = previous_state
		.1
		.iter()
		.map(|n| *n as i64 + final_min)
		.sum::<i64>();
	println!(
		"after {} generations plant sum is: {}",
		GENERATIONS_PART_2,
		aoc_utils::output::highlight(final_sum),
	);

	Ok(())
}
