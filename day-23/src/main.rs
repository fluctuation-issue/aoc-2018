use std::str::FromStr;

#[derive(Eq, PartialEq, Debug, Hash, Copy, Clone)]
struct Position {
	x: i128,
	y: i128,
	z: i128,
}

impl Position {
	fn manhattan_distance_to(&self, other: &Self) -> i128 {
		(self.x - other.x).abs() + (self.y - other.y).abs() + (self.z - other.z).abs()
	}

	fn manhattan_distance_to_origin(&self) -> i128 {
		self.x.abs() + self.y.abs() + self.z.abs()
	}
}

impl std::fmt::Display for Position {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "({}, {}, {})", self.x, self.y, self.z)
	}
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
struct Cuboid {
	start_corner: Position,
	width: i128,
	height: i128,
	depth: i128,
}

impl Cuboid {
	fn size(&self) -> i128 {
		self.width * self.height * self.depth
	}

	#[inline]
	fn min_x(&self) -> i128 {
		self.start_corner.x
	}

	#[inline]
	fn min_y(&self) -> i128 {
		self.start_corner.y
	}

	#[inline]
	fn min_z(&self) -> i128 {
		self.start_corner.z
	}

	#[inline]
	fn max_x(&self) -> i128 {
		self.start_corner.x + self.width - 1
	}

	#[inline]
	fn max_y(&self) -> i128 {
		self.start_corner.y + self.height - 1
	}

	#[inline]
	fn max_z(&self) -> i128 {
		self.start_corner.z + self.depth - 1
	}
}

#[derive(Eq, PartialEq, Debug)]
struct Nanorobot {
	position: Position,
	radius: i128,
}

impl Nanorobot {
	fn is_in_range(&self, other: &Self) -> bool {
		self.position.manhattan_distance_to(&other.position) <= other.radius
	}
}

impl std::str::FromStr for Nanorobot {
	type Err = Box<dyn std::error::Error>;
	fn from_str(input: &str) -> Result<Self, Self::Err> {
		let input = input.strip_prefix("pos=<").ok_or("position is missing")?;
		let position_end = input.find('>').ok_or("position is not ended")?;
		let position_components = input[..position_end]
			.split(',')
			.filter_map(|component| {
				let component = component.trim();
				if component.is_empty() {
					None
				} else {
					Some(component.parse::<i128>())
				}
			})
			.take(3)
			.collect::<Result<Vec<i128>, std::num::ParseIntError>>()?;
		if position_components.len() < 3 {
			return Err("position requires 3 components".into());
		}
		let position = Position {
			x: position_components[0],
			y: position_components[1],
			z: position_components[2],
		};
		let radius = input[position_end + 1..]
			.trim()
			.strip_prefix(',')
			.ok_or("radius could not be found")?
			.trim()
			.strip_prefix("r=")
			.ok_or("radius is not provided")?
			.trim()
			.parse::<i128>()
			.map_err(|error| format!("error parsing radius integer: {}", error))?;
		if radius < 1 {
			Err("radius can not be lower than 1".into())
		} else {
			Ok(Self { position, radius })
		}
	}
}

fn find_robots_in_range_of_strongest_one(robots: &[Nanorobot]) -> aoc_utils::Result<usize> {
	let strongest_robot = robots
		.iter()
		.max_by_key(|robot| robot.radius)
		.ok_or("could not find strongest robot")?;
	let robots_in_range = robots
		.iter()
		.filter(|robot| robot.is_in_range(strongest_robot))
		.count();
	Ok(robots_in_range)
}

fn cuboid_intersects_with_robot(cuboid: &Cuboid, robot: &Nanorobot) -> bool {
	let x = std::cmp::max(
		cuboid.min_x(),
		std::cmp::min(robot.position.x, cuboid.max_x()),
	);
	let y = std::cmp::max(
		cuboid.min_y(),
		std::cmp::min(robot.position.y, cuboid.max_y()),
	);
	let z = std::cmp::max(
		cuboid.min_z(),
		std::cmp::min(robot.position.z, cuboid.max_z()),
	);
	let bounded_position = Position { x, y, z };
	bounded_position.manhattan_distance_to(&robot.position) <= robot.radius
}

#[derive(Eq, PartialEq, Hash)]
struct CuboidState {
	cuboid: Cuboid,
	robots_intersecting: usize,
}

impl std::cmp::Ord for CuboidState {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		self.robots_intersecting
			.cmp(&other.robots_intersecting) // area with most robots
			.then_with(|| self.cuboid.size().cmp(&other.cuboid.size())) // then taller area
			.then_with(|| {
				other
					.cuboid
					.start_corner
					.manhattan_distance_to_origin()
					.cmp(&self.cuboid.start_corner.manhattan_distance_to_origin())
			}) // then closest to origin
	}
}

impl std::cmp::PartialOrd for CuboidState {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

fn split_cuboid(cuboid: &Cuboid) -> Vec<Cuboid> {
	let first_width = cuboid.width / 2;
	let first_height = cuboid.height / 2;
	let first_depth = cuboid.depth / 2;

	let mut result = Vec::with_capacity(8);
	for i in 0..8 {
		let is_upper_z = (i / 4) == 1;
		let is_upper_y = ((i % 4) / 2) == 1;
		let is_upper_x = i % 2 == 1;

		let start_x = if is_upper_x {
			cuboid.start_corner.x + first_width
		} else {
			cuboid.start_corner.x
		};
		let start_y = if is_upper_y {
			cuboid.start_corner.y + first_height
		} else {
			cuboid.start_corner.y
		};
		let start_z = if is_upper_z {
			cuboid.start_corner.z + first_depth
		} else {
			cuboid.start_corner.z
		};
		let width = if is_upper_x {
			cuboid.width - first_width
		} else {
			first_width
		};
		let height = if is_upper_x {
			cuboid.height - first_height
		} else {
			first_height
		};
		let depth = if is_upper_x {
			cuboid.depth - first_depth
		} else {
			first_depth
		};

		let new_cuboid = Cuboid {
			start_corner: Position {
				x: start_x,
				y: start_y,
				z: start_z,
			},
			width,
			height,
			depth,
		};
		if width > 0 && height > 0 && depth > 0 {
			result.push(new_cuboid);
		}
	}
	result
}

fn find_min_point_intersecting_max_robots(robots: &[Nanorobot]) -> Option<Position> {
	use std::collections::BinaryHeap;
	let mut heap = BinaryHeap::new();
	let (max_x, max_y, max_z) =
		robots
			.iter()
			.fold((i128::MIN, i128::MIN, i128::MIN), |acc, robot| {
				(
					std::cmp::max(acc.0, robot.position.x + robot.radius + 1),
					std::cmp::max(acc.1, robot.position.y + robot.radius + 1),
					std::cmp::max(acc.2, robot.position.z + robot.radius + 1),
				)
			});
	heap.push(CuboidState {
		cuboid: Cuboid {
			start_corner: Position { x: 0, y: 0, z: 0 },
			width: max_x,
			height: max_y,
			depth: max_z,
		},
		robots_intersecting: robots.len(),
	});
	eprintln!();
	while let Some(state) = heap.pop() {
		eprintln!(
			"\x1b[1A\x1b[1Kremaining: {} / robots: {}, current corner: {} / w: {} / h: {} / d: {}",
			heap.len(),
			state.robots_intersecting,
			state.cuboid.start_corner,
			state.cuboid.width,
			state.cuboid.height,
			state.cuboid.depth
		);
		if state.cuboid.size() == 1 {
			return Some(state.cuboid.start_corner);
		}
		let new_cuboids = split_cuboid(&state.cuboid);
		for new_cuboid in new_cuboids {
			let new_state = CuboidState {
				cuboid: new_cuboid,
				robots_intersecting: robots
					.iter()
					.filter(|robot| cuboid_intersects_with_robot(&new_cuboid, robot))
					.count(),
			};
			heap.push(new_state);
		}
	}
	None
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let robots = lines
		.map(|line| Nanorobot::from_str(&line?))
		.collect::<aoc_utils::Result<Vec<Nanorobot>>>()?;
	let robots_in_range = find_robots_in_range_of_strongest_one(&robots)?;
	println!(
		"number of robots in range: {}",
		aoc_utils::output::highlight(robots_in_range)
	);

	let minimum_position_with_most_robots =
		find_min_point_intersecting_max_robots(&robots).ok_or("could not find minimum position")?;
	eprintln!();
	eprintln!(
		"minimum position within range of most robots: {}",
		aoc_utils::output::highlight_soft(minimum_position_with_most_robots)
	);
	println!(
		"distance to origin: {}",
		aoc_utils::output::highlight(minimum_position_with_most_robots.manhattan_distance_to_origin())
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{
		find_min_point_intersecting_max_robots, find_robots_in_range_of_strongest_one, Nanorobot,
		Position,
	};
	use std::str::FromStr;

	#[test]
	fn test_find_robots_in_range_of_strongest_one() {
		aoc_utils::test::assert_solution_from_example(
			|lines| {
				let robots = lines
					.map(|line| Ok(Nanorobot::from_str(&line?)?))
					.collect::<aoc_utils::Result<Vec<Nanorobot>>>()?;
				find_robots_in_range_of_strongest_one(&robots)
			},
			aoc_utils::test::ExampleInputFilePath::Version(1),
			7,
		)
		.expect("could not run example 1");
	}

	#[test]
	fn test_find_min_point_intersecting_max_robots() {
		aoc_utils::test::assert_solution_from_example(
			|lines| {
				let robots = lines
					.map(|line| Ok(Nanorobot::from_str(&line?)?))
					.collect::<aoc_utils::Result<Vec<Nanorobot>>>()?;
				let point =
					find_min_point_intersecting_max_robots(&robots).ok_or("did not find point")?;
				Ok(point.manhattan_distance_to_origin())
			},
			aoc_utils::test::ExampleInputFilePath::Version(2),
			36,
		)
		.expect("could not run example 2");
	}

	#[test]
	fn test_parse_nanorobot() {
		assert_eq!(
			Nanorobot::from_str("pos=<117065301,52175790,24272072>, r=7370833").unwrap(),
			Nanorobot {
				position: Position {
					x: 117065301,
					y: 52175790,
					z: 24272072
				},
				radius: 7370833
			}
		);
	}
}
