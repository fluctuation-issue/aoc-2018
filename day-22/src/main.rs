use day_22::{find_quickest_path, Cave, RegionType};

fn parse_cave(mut lines: aoc_utils::input::Lines) -> aoc_utils::Result<(Cave, usize, usize)> {
	let depth = lines
		.next()
		.ok_or("could not read first line")??
		.strip_prefix("depth:")
		.ok_or("could not get depth")?
		.trim()
		.parse::<i32>()
		.map_err(|error| format!("error reading depth: {}", error))?;
	let target_components = lines
		.next()
		.ok_or("could not read second line")??
		.strip_prefix("target:")
		.ok_or("could not get target")?
		.trim()
		.split(',')
		.take(2)
		.map(|component| component.parse::<usize>())
		.collect::<Result<Vec<usize>, std::num::ParseIntError>>()
		.map_err(|error| format!("error parsing target integer: {}", error))?;
	if target_components.len() < 2 {
		return Err("not enought coordinate components for target".into());
	}
	let target = (target_components[0], target_components[1]);
	let (width, height) = (target.0 + 1, target.1 + 1);

	let cave = Cave::new(depth, target);
	Ok((cave, width, height))
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let (mut cave, width, height) = parse_cave(lines)?;
	let grid = cave.generate_grid((0, 0), width, height);
	for y in 0..height {
		for x in 0..width {
			let c: char = grid[x + y * width].into();
			eprint!("{}", c);
		}
		eprintln!();
	}

	let risk_level = grid.into_iter().fold(0, |acc, current| {
		acc + match current {
			RegionType::Rocky => 0,
			RegionType::Wet => 1,
			RegionType::Narrow => 2,
		}
	});
	println!(
		"risk level is: {}",
		aoc_utils::output::highlight(risk_level)
	);

	let elapsed_seconds = find_quickest_path(cave.depth(), cave.target());
	println!(
		"minimum seconds to reach target: {}",
		aoc_utils::output::highlight(elapsed_seconds)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::parse_cave;
	use day_22::find_quickest_path;

	#[test]
	fn test_find_quickest_path() {
		aoc_utils::test::assert_solution_from_example(
			|lines| {
				let (cave, _, _) = parse_cave(lines)?;
				Ok(find_quickest_path(cave.depth(), cave.target()))
			},
			aoc_utils::test::ExampleInputFilePath::Default,
			45,
		)
		.expect("could not run find quickest path example");
	}
}
