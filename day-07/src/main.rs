use std::collections::{HashMap, HashSet};
use std::str::FromStr;

struct StepRequirement {
	needed: char,
	next: char,
}

impl std::fmt::Display for StepRequirement {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{} => {}", self.needed, self.next)
	}
}

#[derive(Debug)]
enum ParseStepRequirementError {
	NeededStepMissing,
	NextStepMissing,
	InvalidStepLength {
		expected: usize,
		found: usize,
	},
	InvalidWord {
		expected: String,
		found: Option<String>,
	},
}

impl std::fmt::Display for ParseStepRequirementError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::NeededStepMissing => write!(f, "the needed step is missing"),
			Self::NextStepMissing => write!(f, "the next step is missing"),
			Self::InvalidStepLength { expected, found } => write!(
				f,
				"invalid step length: expected {} / found {}",
				expected, found
			),
			Self::InvalidWord { expected, found } => match found {
				Some(found) => write!(
					f,
					"expected word `{}` did not match found word `{}`",
					expected, found
				),
				None => write!(f, "did not found expected word `{}`", expected),
			},
		}
	}
}

impl std::error::Error for ParseStepRequirementError {}

impl std::str::FromStr for StepRequirement {
	type Err = ParseStepRequirementError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		// "Step C must be finished before step A can begin.
		let mut words = string.split_whitespace();
		expect_step_word(words.next(), "Step")?;
		let needed_step = parse_step(words.next().ok_or(Self::Err::NeededStepMissing)?)?;
		expect_step_word(words.next(), "must")?;
		expect_step_word(words.next(), "be")?;
		expect_step_word(words.next(), "finished")?;
		expect_step_word(words.next(), "before")?;
		expect_step_word(words.next(), "step")?;
		let next_step = parse_step(words.next().ok_or(Self::Err::NextStepMissing)?)?;
		expect_step_word(words.next(), "can")?;
		expect_step_word(words.next(), "begin.")?;
		Ok(Self {
			needed: needed_step,
			next: next_step,
		})
	}
}

fn expect_step_word(word: Option<&str>, expected: &str) -> Result<(), ParseStepRequirementError> {
	if word == Some(expected) {
		Ok(())
	} else {
		Err(ParseStepRequirementError::InvalidWord {
			expected: String::from(expected),
			found: word.map(String::from),
		})
	}
}

fn parse_step(step_word: &str) -> Result<char, ParseStepRequirementError> {
	if step_word.len() == 1 {
		Ok(step_word.chars().next().unwrap())
	} else {
		Err(ParseStepRequirementError::InvalidStepLength {
			expected: 1,
			found: step_word.len(),
		})
	}
}

fn get_possible_next_steps(
	requirements: &HashMap<char, Vec<char>>,
	done: &str,
	remaining: &[char],
) -> Vec<char> {
	let mut result = Vec::new();
	for step in remaining {
		let needed_steps = requirements.get(step).unwrap();
		let can_perform_step = needed_steps
			.iter()
			.all(|needed_step| done.contains(*needed_step));
		if can_perform_step {
			result.push(*step);
		}
	}
	result.sort_unstable();
	result
}

fn get_remaining_and_requirements_by_step(
	requirements: &[StepRequirement],
) -> (Vec<char>, HashMap<char, Vec<char>>) {
	let remaining = requirements
		.iter()
		.map(|requirement_step| requirement_step.next)
		.chain(
			requirements
				.iter()
				.map(|requirement_step| requirement_step.needed),
		)
		.collect::<HashSet<_>>()
		.into_iter()
		.collect::<Vec<_>>();
	let requirements: HashMap<char, Vec<char>> =
		requirements
			.iter()
			.fold(HashMap::new(), |mut acc, current| {
				match acc.get_mut(&current.next) {
					Some(requirement) => (*requirement).push(current.needed),
					None => {
						acc.insert(current.next, vec![current.needed]);
					}
				}
				match acc.get(&current.needed) {
					Some(_) => (),
					None => {
						acc.insert(current.needed, vec![]);
					}
				}
				acc
			});
	(remaining, requirements)
}

fn part_1(requirements: &[StepRequirement]) -> String {
	let (mut remaining, requirements) = get_remaining_and_requirements_by_step(requirements);

	let mut result = String::new();

	while !remaining.is_empty() {
		let possible_steps = get_possible_next_steps(&requirements, &result, &remaining);
		let new_step = possible_steps
			.into_iter()
			.next()
			.expect("did not find next step");
		remaining.remove(remaining.iter().position(|step| step == &new_step).unwrap());
		result.push(new_step);
	}
	result
}

fn get_time_to_perform_step(step: char) -> u32 {
	60 + (step as u8 - b'A' + 1) as u32
}

fn all_jobs_done(workers: &[Option<(char, u32)>]) -> bool {
	workers.iter().all(|worker| worker.is_none())
}

fn start_step_if_possible_is_not_empty<F: Fn(char) -> u32>(
	possible_steps: &mut Vec<char>,
	remaining: &mut Vec<char>,
	worker: &mut Option<(char, u32)>,
	get_time_for_step: &F,
) {
	if !possible_steps.is_empty() {
		let new_step = possible_steps.remove(0);
		remaining.remove(remaining.iter().position(|step| step == &new_step).unwrap());
		*worker = Some((new_step, get_time_for_step(new_step) - 1));
	}
}

fn tick_workers<F: Fn(char) -> u32>(
	requirements: &HashMap<char, Vec<char>>,
	remaining: &mut Vec<char>,
	workers: &mut [Option<(char, u32)>],
	done: &mut String,
	get_time_for_step: &F,
) {
	let mut possible_steps = get_possible_next_steps(requirements, done, remaining);

	for worker in workers.iter_mut() {
		match worker {
			Some(current_worker) => {
				if current_worker.1 > 0 {
					current_worker.1 -= 1;
				}
				if current_worker.1 == 0 {
					done.push(current_worker.0);
					*worker = None;
					start_step_if_possible_is_not_empty(
						&mut possible_steps,
						remaining,
						worker,
						get_time_for_step,
					);
				}
			}
			None => {
				start_step_if_possible_is_not_empty(
					&mut possible_steps,
					remaining,
					worker,
					get_time_for_step,
				);
			}
		}
	}
}

fn part_2<F: Fn(char) -> u32>(
	requirements: &[StepRequirement],
	number_of_workers: usize,
	get_time_for_step: &F,
) -> (usize, String) {
	let (mut remaining, requirements) = get_remaining_and_requirements_by_step(requirements);
	let mut result = String::new();
	let mut workers = vec![Option::<(char, u32)>::None; number_of_workers];
	let mut seconds = 0;
	while !remaining.is_empty() || !all_jobs_done(&workers) {
		tick_workers(
			&requirements,
			&mut remaining,
			&mut workers,
			&mut result,
			get_time_for_step,
		);
		seconds += 1;
	}
	(seconds, result)
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let requirements = lines
		.map(|line| Ok(StepRequirement::from_str(&line?)?))
		.collect::<aoc_utils::Result<Vec<StepRequirement>>>()?;
	let step_executions_order = part_1(&requirements);
	println!(
		"step executions order: {}",
		aoc_utils::output::highlight(step_executions_order)
	);

	let step_executions_time = part_2(&requirements, 5, &get_time_to_perform_step).0;
	println!(
		"step executions time with workers: {}",
		aoc_utils::output::highlight(step_executions_time)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{part_1, part_2, StepRequirement};
	use std::str::FromStr;

	#[test]
	fn test_part_1() {
		aoc_utils::test::assert_solution_from_example(
			|lines| {
				Ok(part_1(
					&lines
						.map(|line| Ok(StepRequirement::from_str(&line?)?))
						.collect::<aoc_utils::Result<Vec<StepRequirement>>>()?,
				))
			},
			aoc_utils::test::ExampleInputFilePath::Default,
			String::from("CABDFE"),
		)
		.expect("could not run example for part 1");
	}

	#[test]
	fn test_part_2() {
		aoc_utils::test::assert_solution_from_example(
			|lines| {
				Ok(part_2(
					&lines
						.map(|line| Ok(StepRequirement::from_str(&line?)?))
						.collect::<aoc_utils::Result<Vec<StepRequirement>>>()?,
					2,
					&|step| (step as u8 - b'A' + 1) as u32,
				))
			},
			aoc_utils::test::ExampleInputFilePath::Default,
			(15, String::from("CABFDE")),
		)
		.expect("could not run example for part 2");
	}
}
