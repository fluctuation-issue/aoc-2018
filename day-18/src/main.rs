use day_18::{parse_forest, Acre, Forest};

#[derive(Eq, PartialEq, Debug)]
struct WoodedResource {
	trees_count: usize,
	lumberyards_count: usize,
}

impl WoodedResource {
	fn from_forest(forest: &Forest) -> Self {
		Self {
			trees_count: forest
				.acres()
				.iter()
				.filter(|acre| matches!(acre, Acre::Trees))
				.count(),
			lumberyards_count: forest
				.acres()
				.iter()
				.filter(|acre| matches!(acre, Acre::Lumberyard))
				.count(),
		}
	}

	fn get_total_resource_value(&self) -> usize {
		self.trees_count * self.lumberyards_count
	}
}

fn part_1(forest: Forest) -> WoodedResource {
	let mut incubator = forest.incubator();
	let incubated_forest = incubator.nth(9).expect("could not get incubated forest");
	WoodedResource::from_forest(&incubated_forest)
}

fn part_2(forest: Forest) -> WoodedResource {
	const LIMIT: usize = 1_000_000_000;
	let mut seen_states = Vec::<Forest>::new();
	let mut incubator = forest.incubator();
	eprintln!();
	for minute in 1..LIMIT {
		if minute % 1000 == 0 {
			let percent = (minute as f32 / LIMIT as f32 * 100.0).floor() as u8;
			eprintln!("\x1b[1A\x1b[1K{}% {} / {}", percent, minute, LIMIT);
		}
		let forest = incubator.next().unwrap();
		if let Some(index) = seen_states.iter().position(|seen| seen == &forest) {
			let cycle_length = seen_states.len() - index;
			let remaining = LIMIT - minute;
			let target_forest_index = remaining % cycle_length + index;
			return WoodedResource::from_forest(&seen_states[target_forest_index]);
		}
		seen_states.push(forest.clone());
	}
	let incubated_forest = incubator.next().expect("could not get incubated forest");
	WoodedResource::from_forest(&incubated_forest)
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines_to_vec()?;
	let forest = parse_forest(lines.into_iter())?;
	let wooded_resource = part_1(forest.clone());
	println!("After 10 minutes, there are {} wooded acres and {} lumberyard acres.\nThe total resource value is {}", wooded_resource.trees_count, wooded_resource.lumberyards_count, aoc_utils::output::highlight(wooded_resource.get_total_resource_value()));

	let wooded_resource = part_2(forest);
	println!("After 1 billion minutes, there are {} wooded acres and {} lumberyard acres.\nThe total resource value is {}", wooded_resource.trees_count, wooded_resource.lumberyards_count, aoc_utils::output::highlight(wooded_resource.get_total_resource_value()));
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{part_1, WoodedResource};
	use crate::parse_forest;

	#[test]
	fn test_part_1() {
		aoc_utils::test::assert_solution_from_example(
			|lines| {
				Ok(part_1(parse_forest(
					lines.collect::<std::io::Result<Vec<String>>>()?.into_iter(),
				)?))
			},
			aoc_utils::test::ExampleInputFilePath::Default,
			WoodedResource {
				trees_count: 37,
				lumberyards_count: 31,
			},
		)
		.expect("could not run example part 1");
	}
}
