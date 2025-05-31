use std::collections::{BinaryHeap, HashMap, HashSet};

#[derive(Eq, PartialEq, Debug, Clone, Copy)]
pub enum RegionType {
	Rocky,
	Narrow,
	Wet,
}

impl From<RegionType> for char {
	fn from(region_type: RegionType) -> char {
		match region_type {
			RegionType::Rocky => '.',
			RegionType::Wet => '=',
			RegionType::Narrow => '|',
		}
	}
}

pub struct Cave {
	depth: i32,
	target: (usize, usize),
	erosion_levels: HashMap<(usize, usize), Vec<i32>>,
	region_types: HashMap<(usize, usize), Vec<RegionType>>,
}

impl Cave {
	pub fn new(depth: i32, target: (usize, usize)) -> Self {
		Self {
			depth,
			target,
			erosion_levels: HashMap::new(),
			region_types: HashMap::new(),
		}
	}

	pub fn depth(&self) -> i32 {
		self.depth
	}

	pub fn target(&self) -> (usize, usize) {
		self.target
	}

	pub fn generate_grid(
		&mut self,
		origin: (usize, usize),
		width: usize,
		height: usize,
	) -> Vec<RegionType> {
		let mut result = Vec::new();
		for y in origin.1..origin.1 + height {
			for x in origin.0..origin.0 + width {
				result.push(self.get_region_type_at((x, y)));
			}
		}
		result
	}

	#[inline]
	fn get_region_type_at(&mut self, position: (usize, usize)) -> RegionType {
		fn get_region_type_in_area(
			area: &[RegionType],
			global_position: (usize, usize),
			area_width: usize,
			area_height: usize,
		) -> RegionType {
			let x = global_position.0 % area_width;
			let y = global_position.1 % area_height;
			area[x + y * area_width]
		}

		let (area_width, area_height) = (self.target.0, self.target.1);
		let area_coordinates = (position.0 / area_width, position.1 / area_height);
		match self.region_types.get(&area_coordinates) {
			Some(area) => get_region_type_in_area(area, position, area_width, area_height),
			None => {
				let area = self.load_area(area_coordinates, area_width, area_height);
				get_region_type_in_area(area, position, area_width, area_height)
			}
		}
	}

	fn load_first_row(
		&self,
		area_coordinates: (usize, usize),
		area_width: usize,
		area_height: usize,
		erosion_levels: &mut [i32],
	) {
		if area_coordinates.1 == 0 {
			for x in area_coordinates.0 * area_width..(area_coordinates.0 + 1) * area_width {
				erosion_levels[x % area_width] =
					self.get_erosion_level_from_geological_index(x as i32 * 16807);
			}
		} else {
			let top_area = self
				.erosion_levels
				.get(&(area_coordinates.0, area_coordinates.1 - 1))
				.unwrap();
			let top_row = &top_area[(area_height - 1) * area_width..];
			let area_contains_target =
				(self.target.0 / area_width, self.target.1 / area_height) == area_coordinates;
			let mut left = if area_contains_target {
				self.get_erosion_level_from_geological_index(0)
			} else if area_coordinates.0 == 0 {
				self.get_erosion_level_from_geological_index(
					(area_coordinates.1 * area_height) as i32 * 48271,
				)
			} else {
				let left_erosion_level = self
					.erosion_levels
					.get(&(area_coordinates.0 - 1, area_coordinates.1))
					.unwrap()[area_width - 1];
				self.get_erosion_level_from_geological_index(left_erosion_level * top_row[0])
			};
			erosion_levels[0] = left;

			for x in 1..area_width {
				let current_erosion_level =
					self.get_erosion_level_from_geological_index(top_row[x] * left);
				erosion_levels[x] = current_erosion_level;
				left = current_erosion_level;
			}
		}
	}

	fn load_first_column(
		&self,
		area_coordinates: (usize, usize),
		area_width: usize,
		area_height: usize,
		erosion_levels: &mut [i32],
	) {
		if area_coordinates.0 == 0 {
			for y in area_coordinates.1 * area_height..(area_coordinates.1 + 1) * area_height {
				erosion_levels[(y % area_height) * area_width] =
					self.get_erosion_level_from_geological_index(y as i32 * 48271);
			}
		} else {
			let left_area = self
				.erosion_levels
				.get(&(area_coordinates.0 - 1, area_coordinates.1))
				.unwrap();
			let left_column = (0..area_height)
				.map(|y| left_area[area_width - 1 + y * area_width])
				.collect::<Vec<i32>>();
			let mut top = erosion_levels[0];

			for y in 1..area_height {
				let current_erosion_level =
					self.get_erosion_level_from_geological_index(left_column[y] * top);
				erosion_levels[y * area_width] = current_erosion_level;
				top = current_erosion_level;
			}
		}
	}

	fn complete_area(&self, area_width: usize, area_height: usize, erosion_levels: &mut [i32]) {
		for y in 1..area_height {
			for x in 1..area_width {
				let top = erosion_levels[x + (y - 1) * area_width];
				let left = erosion_levels[(x - 1) + y * area_width];
				let geological_index = top * left;
				erosion_levels[x + y * area_width] =
					self.get_erosion_level_from_geological_index(geological_index);
			}
		}
	}

	fn load_erosion_levels(
		&mut self,
		area_coordinates: (usize, usize),
		area_width: usize,
		area_height: usize,
	) -> Vec<i32> {
		let mut erosion_levels = vec![0i32; area_width * area_height];
		let is_origin_area = area_coordinates == (0, 0);
		self.load_first_row(
			area_coordinates,
			area_width,
			area_height,
			&mut erosion_levels,
		);
		self.load_first_column(
			area_coordinates,
			area_width,
			area_height,
			&mut erosion_levels,
		);
		if is_origin_area {
			erosion_levels[0] = self.get_erosion_level_from_geological_index(0);
		}

		self.complete_area(area_width, area_height, &mut erosion_levels);

		self.erosion_levels
			.insert(area_coordinates, erosion_levels.clone());

		erosion_levels
	}

	fn load_upper_area(
		&mut self,
		area_coordinates: (usize, usize),
		area_width: usize,
		area_height: usize,
	) {
		if area_coordinates.1 > 0
			&& !self
				.region_types
				.contains_key(&(area_coordinates.0, area_coordinates.1 - 1))
		{
			self.load_area(
				(area_coordinates.0, area_coordinates.1 - 1),
				area_width,
				area_height,
			);
		}
	}

	fn load_left_area(
		&mut self,
		area_coordinates: (usize, usize),
		area_width: usize,
		area_height: usize,
	) {
		if area_coordinates.0 > 0
			&& !self
				.region_types
				.contains_key(&(area_coordinates.0 - 1, area_coordinates.1))
		{
			self.load_area(
				(area_coordinates.0 - 1, area_coordinates.1),
				area_width,
				area_height,
			);
		}
	}

	fn load_area(
		&mut self,
		area_coordinates: (usize, usize),
		area_width: usize,
		area_height: usize,
	) -> &Vec<RegionType> {
		self.load_upper_area(area_coordinates, area_width, area_height);
		self.load_left_area(area_coordinates, area_width, area_height);

		let erosion_levels = self.load_erosion_levels(area_coordinates, area_width, area_height);
		let region_types = erosion_levels
			.iter()
			.copied()
			.map(get_region_type_from_erosion_level)
			.collect();
		self.region_types.insert(area_coordinates, region_types);
		self.region_types.get(&area_coordinates).unwrap()
	}

	fn get_erosion_level_from_geological_index(&self, geological_index: i32) -> i32 {
		(self.depth + geological_index) % 20183
	}
}

fn get_region_type_from_erosion_level(erosion_level: i32) -> RegionType {
	match erosion_level % 3 {
		0 => RegionType::Rocky,
		1 => RegionType::Wet,
		2 => RegionType::Narrow,
		_ => unreachable!(),
	}
}

#[derive(Eq, PartialEq, Copy, Clone, Debug, Hash)]
enum Tool {
	Torch,
	ClimbingGear,
}

#[derive(Eq, PartialEq, Copy, Clone, Debug, Hash)]
struct RescueState {
	equipment: Option<Tool>,
	position: (i32, i32),
	distance_left: i32,
	elapsed_seconds: i32,
}

impl std::cmp::Ord for RescueState {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		other
			.elapsed_seconds
			.cmp(&self.elapsed_seconds)
			.then_with(|| other.distance_left.cmp(&self.distance_left))
	}
}

impl std::cmp::PartialOrd for RescueState {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

fn is_equipment_allowed(region_type: &RegionType, equipment: &Option<Tool>) -> bool {
	match region_type {
		RegionType::Rocky => matches!(equipment, Some(Tool::Torch) | Some(Tool::ClimbingGear)),
		RegionType::Wet => matches!(equipment, None | Some(Tool::ClimbingGear)),
		RegionType::Narrow => matches!(equipment, None | Some(Tool::Torch)),
	}
}

pub fn find_quickest_path(cave_system_depth: i32, target: (usize, usize)) -> i32 {
	let mut cave = Cave::new(cave_system_depth, target);
	cave.generate_grid((0, 0), target.0 * 2, target.1 * 2);

	let equipments: Vec<Option<Tool>> = vec![None, Some(Tool::Torch), Some(Tool::ClimbingGear)];
	let mut heap = BinaryHeap::new();
	heap.push(RescueState {
		equipment: Some(Tool::Torch),
		position: (0, 0),
		elapsed_seconds: 0,
		distance_left: (target.0 + target.1) as i32,
	});
	let mut quickest_path_seconds = i32::MAX;
	let mut seen = HashSet::new();
	let target = (target.0 as i32, target.1 as i32);

	println!();
	while let Some(state) = heap.pop() {
		println!(
			"\x1b[1A[\x1b[1Kleft to check: {} / current minimum time: {} / position: {} {}",
			heap.len(),
			quickest_path_seconds,
			state.position.0,
			state.position.1
		);

		if seen.contains(&(state.position, state.equipment)) {
			continue;
		}
		seen.insert((state.position, state.equipment));

		// current is longer
		if state.elapsed_seconds >= quickest_path_seconds {
			continue;
		}
		// destination has been reached
		if state.position == target {
			match state.equipment {
				Some(Tool::Torch) => {
					quickest_path_seconds =
						std::cmp::min(quickest_path_seconds, state.elapsed_seconds)
				}
				Some(Tool::ClimbingGear) => {
					quickest_path_seconds =
						std::cmp::min(quickest_path_seconds, state.elapsed_seconds + 7)
				}
				None => unreachable!("target must be a rocky region"),
			}
			continue;
		}

		// change equipment
		let current_region_type =
			cave.get_region_type_at((state.position.0 as usize, state.position.1 as usize));
		for new_equipment in &equipments {
			if is_equipment_allowed(&current_region_type, new_equipment)
				&& !seen.contains(&(state.position, *new_equipment))
			{
				let mut new_state = state;
				new_state.equipment = *new_equipment;
				new_state.elapsed_seconds += 7;
				heap.push(new_state);
			}
		}
		// move
		if state.position != target {
			let possible_positions = [
				(state.position.0 + 1, state.position.1),
				(state.position.0 - 1, state.position.1),
				(state.position.0, state.position.1 + 1),
				(state.position.0, state.position.1 - 1),
			];
			for possible_position in possible_positions
				.into_iter()
				.filter(|position| position.0 > -1 && position.1 > -1)
			{
				let new_region_type = cave.get_region_type_at((
					possible_position.0 as usize,
					possible_position.1 as usize,
				));
				if !is_equipment_allowed(&new_region_type, &state.equipment)
					|| seen.contains(&(possible_position, state.equipment))
				{
					continue;
				}
				let mut new_state = state;
				new_state.position = possible_position;
				new_state.distance_left =
					(possible_position.0 - target.0).abs() + (possible_position.1 - target.1).abs();
				new_state.elapsed_seconds += 1;
				heap.push(new_state);
			}
		}
	}
	quickest_path_seconds
}

#[cfg(test)]
mod tests {
	use super::Cave;

	#[test]
	fn test_generate_cave_grid() {
		let mut cave = Cave::new(510, (10, 10));
		let grid = cave.generate_grid((0, 0), 16, 16);
		assert_eq!(grid.len(), 256);
		let grid_lines = grid
			.into_iter()
			.map(|region| -> char { region.into() })
			.collect::<Vec<char>>()
			.chunks(16)
			.map(|line| line.iter().collect::<String>())
			.collect::<Vec<String>>();
		let grid_string = grid_lines.join("\n");

		assert_eq!(
			grid_string,
			r#".=.|=.|.|=.|=|=.
.|=|=|||..|.=...
.==|....||=..|==
=.|....|.==.|==.
=|..==...=.|==..
=||.=.=||=|=..|=
|.=.===|||..=..|
|..==||=.|==|===
.=..===..=|.|||.
.======|||=|=.|=
.===|=|===.===||
=|||...|==..|=.|
=.=|=.=..=.||==|
||=|=...|==.=|==
|=.=||===.|||===
||.|==.|.|.||=||"#
		);
	}
}
