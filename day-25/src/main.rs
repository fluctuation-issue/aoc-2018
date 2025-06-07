use std::str::FromStr;

#[derive(Debug)]
struct Point(i32, i32, i32, i32);

impl Point {
	fn manhattan_distance_to(&self, other: &Self) -> i32 {
		(self.0 - other.0).abs()
			+ (self.1 - other.1).abs()
			+ (self.2 - other.2).abs()
			+ (self.3 - other.3).abs()
	}
}

impl std::str::FromStr for Point {
	type Err = &'static str;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		let components = string
			.split(',')
			.map(|component| component.trim())
			.filter(|component| !component.is_empty())
			.take(4)
			.map(|component| component.parse::<i32>())
			.collect::<Result<Vec<i32>, std::num::ParseIntError>>()
			.map_err(|_| "error parsing integer")?;
		Ok(Self(
			components[0],
			components[1],
			components[2],
			components[3],
		))
	}
}

fn parse_points(lines: aoc_utils::input::Lines) -> aoc_utils::Result<Vec<Point>> {
	lines.map(|line| Ok(Point::from_str(&line?)?)).collect()
}

fn find_constellations_count(points: &[Point]) -> usize {
	let mut constellations: Vec<Vec<&Point>> = Vec::new();
	for point in points {
		let matching_constellation_indices = constellations
			.iter()
			.enumerate()
			.filter_map(|(constellation_index, constellation)| {
				if constellation.iter().any(|constellation_point| {
					constellation_point.manhattan_distance_to(point) < 4
				}) {
					Some(constellation_index)
				} else {
					None
				}
			})
			.collect::<Vec<usize>>();
		match matching_constellation_indices.len() {
			0 => constellations.push(vec![point]),
			1 => constellations[matching_constellation_indices[0]].push(point),
			_ => {
				let mut merged_constellation = vec![point];
				for index in matching_constellation_indices.into_iter().rev() {
					merged_constellation.extend(constellations.remove(index));
				}
				constellations.push(merged_constellation);
			}
		}
	}
	constellations.len()
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let points = parse_points(lines)?;
	let constellations_count = find_constellations_count(&points);
	println!(
		"number of constellations: {}",
		aoc_utils::output::highlight(constellations_count)
	);
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{find_constellations_count, parse_points};

	fn run_find_constellations(lines: aoc_utils::input::Lines) -> aoc_utils::Result<usize> {
		Ok(find_constellations_count(&parse_points(lines)?))
	}

	#[test]
	fn test_constellations_example_1() {
		aoc_utils::test::assert_solution_from_example(
			run_find_constellations,
			aoc_utils::test::ExampleInputFilePath::Version(1),
			2,
		)
		.expect("could not run example 1");
	}

	#[test]
	fn test_constellations_example_2() {
		aoc_utils::test::assert_solution_from_example(
			run_find_constellations,
			aoc_utils::test::ExampleInputFilePath::Version(2),
			4,
		)
		.expect("could not run example 2");
	}

	#[test]
	fn test_constellations_example_3() {
		aoc_utils::test::assert_solution_from_example(
			run_find_constellations,
			aoc_utils::test::ExampleInputFilePath::Version(3),
			3,
		)
		.expect("could not run example 3");
	}

	#[test]
	fn test_constellations_example_4() {
		aoc_utils::test::assert_solution_from_example(
			run_find_constellations,
			aoc_utils::test::ExampleInputFilePath::Version(4),
			8,
		)
		.expect("could not run example 4");
	}
}
