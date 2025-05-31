use day_17::{Case, ClayVeinScan, Grid};
use std::str::FromStr;

fn parse_grid(lines: aoc_utils::input::Lines) -> aoc_utils::Result<Grid> {
	let scans = lines
		.map(|line| Ok(ClayVeinScan::from_str(&line?)?))
		.collect::<aoc_utils::Result<Vec<ClayVeinScan>>>()?;
	Ok(Grid::from_scans(&scans))
}

fn part_1(mut grid: Grid) -> usize {
	grid.flood();
	eprintln!("{}", grid);
	let min_y = (0..grid.height())
		.find(|y| (0..grid.width()).any(|x| matches!(grid.get_case(x, *y), Case::Clay)))
		.unwrap();
	grid.get_cases()[min_y * grid.width()..]
		.iter()
		.filter(|case| matches!(case, Case::FlowingWater | Case::RestingWater))
		.count()
}

fn part_2(mut grid: Grid) -> usize {
	grid.flood();
	let min_y = (0..grid.height())
		.find(|y| (0..grid.width()).any(|x| matches!(grid.get_case(x, *y), Case::Clay)))
		.unwrap();
	grid.get_cases()[min_y * grid.width()..]
		.iter()
		.filter(|case| matches!(case, Case::RestingWater))
		.count()
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let grid = parse_grid(lines)?;
	let number_of_water_cases = part_1(grid.clone());
	eprintln!();
	println!(
		"number of water cases: {}",
		aoc_utils::output::highlight(number_of_water_cases)
	);

	let number_of_resting_water_cases = part_2(grid);
	println!(
		"number of resting water cases: {}",
		aoc_utils::output::highlight(number_of_resting_water_cases)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{parse_grid, part_1, part_2};

	#[test]
	fn test_part_1() {
		aoc_utils::test::assert_solution_from_example(
			|lines| Ok(part_1(parse_grid(lines)?)),
			aoc_utils::test::ExampleInputFilePath::Default,
			57,
		)
		.expect("could not run example part 1");
	}

	#[test]
	fn test_part_2() {
		aoc_utils::test::assert_solution_from_example(
			|lines| Ok(part_2(parse_grid(lines)?)),
			aoc_utils::test::ExampleInputFilePath::Default,
			29,
		)
		.expect("could not run example part 2");
	}
}
