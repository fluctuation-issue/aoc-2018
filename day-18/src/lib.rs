#[derive(Copy, Clone, Eq, PartialEq, Debug, Hash)]
pub enum Acre {
	Open,
	Trees,
	Lumberyard,
}

impl std::convert::TryFrom<char> for Acre {
	type Error = &'static str;
	fn try_from(character: char) -> Result<Self, Self::Error> {
		match character {
			'.' => Ok(Self::Open),
			'#' => Ok(Self::Lumberyard),
			'|' => Ok(Self::Trees),
			_ => Err("could not parse acre from unknown character"),
		}
	}
}

impl From<Acre> for char {
	fn from(acre: Acre) -> char {
		match acre {
			Acre::Open => '.',
			Acre::Trees => '|',
			Acre::Lumberyard => '#',
		}
	}
}

/*impl Into<char> for Acre {
	fn into(self) -> char {
		match self {
			Self::Open => '.',
			Self::Trees => '|',
			Self::Lumberyard => '#',
		}
	}
}*/

pub fn parse_forest<S: AsRef<str>, I: std::iter::Iterator<Item = S>>(
	lines: I,
) -> Result<Forest, &'static str> {
	let mut rows = Vec::new();
	let mut width = 0;
	let mut height = 0;
	for line in lines {
		height += 1;
		let acres_row = line
			.as_ref()
			.chars()
			.map(Acre::try_from)
			.collect::<Result<Vec<Acre>, &'static str>>()?;
		width = std::cmp::max(width, acres_row.len());
		rows.push(acres_row);
	}
	let mut result = vec![Acre::Open; width * height];
	for (y, row) in rows.into_iter().enumerate() {
		for (x, acre) in row.into_iter().enumerate() {
			result[x + y * width] = acre;
		}
	}
	Ok(Forest {
		acres: result,
		width,
		height,
	})
}

fn get_neighbours_coordinates(
	width: usize,
	height: usize,
	x: usize,
	y: usize,
) -> Vec<(usize, usize)> {
	let min_x = if x < 1 { 0 } else { x - 1 };
	let max_x = if x + 2 > width { width - 1 } else { x + 1 };
	let min_y = if y < 1 { 0 } else { y - 1 };
	let max_y = if y + 2 > height { height - 1 } else { y + 1 };
	let mut result = Vec::new();
	for current_y in min_y..=max_y {
		for current_x in min_x..=max_x {
			if x == current_x && y == current_y {
				continue;
			}
			result.push((current_x, current_y));
		}
	}
	result
}

fn get_forest_new_generation(previous_forest: &Forest, new_generation: &mut [Acre]) {
	let (width, height) = (previous_forest.width, previous_forest.height);
	let previous_acres = &previous_forest.acres;
	for y in 0..height {
		for x in 0..width {
			let neighbours = get_neighbours_coordinates(width, height, x, y)
				.into_iter()
				.map(|(neighbour_x, neighbour_y)| {
					previous_acres[neighbour_x + neighbour_y * width]
				});

			let current_index = x + y * width;
			match previous_acres[current_index] {
				Acre::Open => {
					// An open acre will become filled with trees if three or more adjacent acres contained trees. Otherwise, nothing happens.
					let surrounding_trees_count = neighbours
						.filter(|neighbour_acre| matches!(neighbour_acre, Acre::Trees))
						.count();
					new_generation[current_index] = if surrounding_trees_count > 2 {
						Acre::Trees
					} else {
						previous_acres[current_index]
					};
				}
				Acre::Trees => {
					// An acre filled with trees will become a lumberyard if three or more adjacent acres were lumberyards. Otherwise, nothing happens.
					let surrounding_lumberyards_count = neighbours
						.filter(|neighbour_acre| matches!(neighbour_acre, Acre::Lumberyard))
						.count();
					new_generation[current_index] = if surrounding_lumberyards_count > 2 {
						Acre::Lumberyard
					} else {
						previous_acres[current_index]
					};
				}
				Acre::Lumberyard => {
					// An acre containing a lumberyard will remain a lumberyard if it was adjacent to at least one other lumberyard and at least one acre containing trees. Otherwise, it becomes open.
					let neighbours = neighbours.collect::<Vec<_>>();
					let was_surrounded_by_at_least_one_lumberyard = neighbours
						.iter()
						.any(|neighbour| matches!(neighbour, Acre::Lumberyard));
					let was_surrounded_by_at_least_one_trees = neighbours
						.iter()
						.any(|neighbour| matches!(neighbour, Acre::Trees));
					new_generation[current_index] = if was_surrounded_by_at_least_one_lumberyard
						&& was_surrounded_by_at_least_one_trees
					{
						Acre::Lumberyard
					} else {
						Acre::Open
					};
				}
			}
		}
	}
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct Forest {
	acres: Vec<Acre>,
	width: usize,
	height: usize,
}

impl Forest {
	pub fn acres(&self) -> &Vec<Acre> {
		&self.acres
	}

	pub fn width(&self) -> usize {
		self.width
	}

	pub fn height(&self) -> usize {
		self.height
	}

	pub fn incubator(self) -> ForestIncubator {
		ForestIncubator::new(self)
	}
}

impl std::fmt::Display for Forest {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		for y in 0..self.height {
			for x in 0..self.width {
				let character: char = self.acres[x + y * self.width].into();
				write!(f, "{}", character)?;
			}
			writeln!(f)?;
		}
		Ok(())
	}
}

pub struct ForestIncubator {
	forest: Forest,
	buffer: Forest,
	minutes_elapsed: usize,
}

impl ForestIncubator {
	pub fn new(forest: Forest) -> Self {
		let buffer = forest.clone();
		Self {
			forest,
			buffer,
			minutes_elapsed: 0,
		}
	}

	pub fn forest(&self) -> &Forest {
		if self.is_buffer_next_generation() {
			&self.forest
		} else {
			&self.buffer
		}
	}

	pub fn minutes_elapsed(&self) -> usize {
		self.minutes_elapsed
	}

	fn is_buffer_next_generation(&self) -> bool {
		self.minutes_elapsed % 2 == 0
	}
}

impl std::iter::Iterator for ForestIncubator {
	type Item = Forest;
	fn next(&mut self) -> Option<Self::Item> {
		let (previous, target) = if self.is_buffer_next_generation() {
			(&self.forest, &mut self.buffer.acres)
		} else {
			(&self.buffer, &mut self.forest.acres)
		};
		get_forest_new_generation(previous, target);
		self.minutes_elapsed += 1;
		Some(self.forest().clone())
	}
}

#[cfg(test)]
mod tests {
	use super::{
		get_forest_new_generation, get_neighbours_coordinates, parse_forest, Forest,
		ForestIncubator,
	};

	fn parse_forest_from_str(input: &str) -> Forest {
		parse_forest(input.split('\n')).expect("could not parse test grid")
	}

	#[test]
	fn test_get_neighbours_coordinates() {
		fn assert_neighbours_equal(
			width: usize,
			height: usize,
			x: usize,
			y: usize,
			expected: &[(usize, usize)],
		) {
			use std::collections::HashSet;
			let neighbours = get_neighbours_coordinates(width, height, x, y)
				.into_iter()
				.collect::<HashSet<_>>();
			let expected = expected.iter().copied().collect::<HashSet<_>>();
			assert_eq!(neighbours, expected);
		}
		assert_neighbours_equal(10, 10, 0, 0, &[(0, 1), (1, 1), (1, 0)]);
		assert_neighbours_equal(
			10,
			10,
			1,
			1,
			&[
				(0, 0),
				(1, 0),
				(2, 0),
				(0, 1),
				(2, 1),
				(0, 2),
				(1, 2),
				(2, 2),
			],
		);
		assert_neighbours_equal(10, 10, 9, 0, &[(8, 0), (8, 1), (9, 1)]);
		assert_neighbours_equal(10, 10, 2, 9, &[(1, 9), (1, 8), (2, 8), (3, 8), (3, 9)]);
	}

	#[test]
	fn test_get_forest_new_generation() {
		let forest = parse_forest_from_str(
			r#".#.#...|#.
.....#|##|
.|..|...#.
..|#.....#
#.#|||#|#|
...#.||...
.|....|...
||...#|.#|
|.||||..|.
...#.|..|."#,
		);
		let mut buffer = forest.acres.clone();
		get_forest_new_generation(&forest, &mut buffer);

		let expected_forest = parse_forest_from_str(
			r#".......##.
......|###
.|..|...#.
..|#||...#
..##||.|#|
...#||||..
||...|||..
|||||.||.|
||||||||||
....||..|."#,
		);
		assert_eq!(buffer, expected_forest.acres);
	}

	#[test]
	fn test_forest_incubator() {
		fn assert_incubator_next_forest(
			incubator: &mut ForestIncubator,
			expected_forest_string: &str,
		) {
			let expected_forest = parse_forest_from_str(expected_forest_string);
			assert_eq!(incubator.next(), Some(expected_forest));
		}

		let forest = parse_forest_from_str(
			r#".#.#...|#.
.....#|##|
.|..|...#.
..|#.....#
#.#|||#|#|
...#.||...
.|....|...
||...#|.#|
|.||||..|.
...#.|..|."#,
		);
		let mut incubator = forest.incubator();

		// minute 1
		assert_incubator_next_forest(
			&mut incubator,
			r#".......##.
......|###
.|..|...#.
..|#||...#
..##||.|#|
...#||||..
||...|||..
|||||.||.|
||||||||||
....||..|."#,
		);

		// minute 2
		assert_incubator_next_forest(
			&mut incubator,
			r#".......#..
......|#..
.|.|||....
..##|||..#
..###|||#|
...#|||||.
|||||||||.
||||||||||
||||||||||
.|||||||||"#,
		);

		// minute 3
		assert_incubator_next_forest(
			&mut incubator,
			r#".......#..
....|||#..
.|.||||...
..###|||.#
...##|||#|
.||##|||||
||||||||||
||||||||||
||||||||||
||||||||||"#,
		);

		// minute 4
		assert_incubator_next_forest(
			&mut incubator,
			r#".....|.#..
...||||#..
.|.#||||..
..###||||#
...###||#|
|||##|||||
||||||||||
||||||||||
||||||||||
||||||||||"#,
		);

		// minute 5
		assert_incubator_next_forest(
			&mut incubator,
			r#"....|||#..
...||||#..
.|.##||||.
..####|||#
.|.###||#|
|||###||||
||||||||||
||||||||||
||||||||||
||||||||||"#,
		);

		// minute 6
		assert_incubator_next_forest(
			&mut incubator,
			r#"...||||#..
...||||#..
.|.###|||.
..#.##|||#
|||#.##|#|
|||###||||
||||#|||||
||||||||||
||||||||||
||||||||||"#,
		);

		// minute 7
		assert_incubator_next_forest(
			&mut incubator,
			r#"...||||#..
..||#|##..
.|.####||.
||#..##||#
||##.##|#|
|||####|||
|||###||||
||||||||||
||||||||||
||||||||||"#,
		);

		// minute 8
		assert_incubator_next_forest(
			&mut incubator,
			r#"..||||##..
..|#####..
|||#####|.
||#...##|#
||##..###|
||##.###||
|||####|||
||||#|||||
||||||||||
||||||||||"#,
		);

		// minute 9
		assert_incubator_next_forest(
			&mut incubator,
			r#"..||###...
.||#####..
||##...##.
||#....###
|##....##|
||##..###|
||######||
|||###||||
||||||||||
||||||||||"#,
		);

		// minute 10
		assert_incubator_next_forest(
			&mut incubator,
			r#".||##.....
||###.....
||##......
|##.....##
|##.....##
|##....##|
||##.####|
||#####|||
||||#|||||
||||||||||"#,
		);
	}
}
