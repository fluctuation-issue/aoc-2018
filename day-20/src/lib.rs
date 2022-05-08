use std::str::FromStr;

#[derive(Clone)]
pub enum Direction {
	North,
	South,
	West,
	East,
}

impl Direction {
	fn offset(&self) -> (i32, i32) {
		match self {
			Self::North => (0, 1),
			Self::South => (0, -1),
			Self::East => (1, 0),
			Self::West => (-1, 0),
		}
	}
}

impl std::convert::TryFrom<char> for Direction {
	type Error = &'static str;
	fn try_from(character: char) -> Result<Self, Self::Error> {
		match character {
			'N' => Ok(Self::North),
			'S' => Ok(Self::South),
			'W' => Ok(Self::West),
			'E' => Ok(Self::East),
			_ => Err("direction not recognized"),
		}
	}
}

pub struct BranchedPath {
	pub segments: Vec<BranchedPathSegment>,
	pub association: BranchedPathAssociation,
}

impl BranchedPath {
	pub fn get_paths(&self) -> Vec<Vec<Direction>> {
		match self.association {
			BranchedPathAssociation::Or => {
				self.segments.iter().map(|segment| match segment {
					BranchedPathSegment::Empty => vec![],
					BranchedPathSegment::Subpath(subpath) => subpath.get_paths(),
					BranchedPathSegment::Steps(steps) => vec![steps.clone()]
				}).flatten().collect()
			}
			BranchedPathAssociation::And => {
				let mut result = vec![vec![]];
				for segment in &self.segments {
					match segment {
						BranchedPathSegment::Empty => (),
						BranchedPathSegment::Subpath(subpath) => {
							let mut new_paths = Vec::new();
							for partial_path in result.into_iter() {
								for path in subpath.get_paths() {
									let mut current_path = partial_path.clone();
									current_path.extend(path);
									new_paths.push(current_path);
								}
							}

							result = new_paths
						}
						BranchedPathSegment::Steps(steps) => {
							for partial_path in result.iter_mut() {
								partial_path.extend(steps.clone());
							}
						}
					}
				}
				result
			},
		}
	}
}

impl std::fmt::Display for BranchedPath {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		let components = self.segments.iter().map(|segment| match segment {
			BranchedPathSegment::Empty => String::from("EMPTY"),
			BranchedPathSegment::Subpath(subpath) => {
				let lines = subpath.to_string().split('\n').map(|line| format!("\t{}", line)).collect::<Vec<String>>();
				lines.join("\n")
			},
			BranchedPathSegment::Steps(directions) => directions.iter().map(|direction| match direction {
				Direction::North => 'N',
				Direction::South => 'S',
				Direction::East => 'E',
				Direction::West => 'W',
			}).collect::<String>(),
		}).collect::<Vec<String>>();
		match self.association {
			BranchedPathAssociation::And => write!(f, "{}", components.join("\n\x1b[34mAND\x1b[0m\n")),
			BranchedPathAssociation::Or => write!(f, "{}", components.join("\n\x1b[34mOR\x1b[0m\n")),
		}
	}
}

pub enum BranchedPathAssociation {
	Or,
	And
}

pub enum BranchedPathSegment {
	Steps(Vec<Direction>),
	Subpath(BranchedPath),
	Empty,
}

impl std::str::FromStr for BranchedPath {
	type Err = &'static str;
	fn from_str(input: &str) -> Result<Self, Self::Err> {
		let mut is_or_association = false;
		let mut parenthesis_counter = 0;
		for character in input.chars() {
			match character {
				'(' => parenthesis_counter += 1,
				')' => parenthesis_counter -= 1,
				'|' => if parenthesis_counter == 0 {
					is_or_association = true;
					break
				},
				_ => (),
			}
		}

		let mut association = BranchedPathAssociation::And;
		let mut segments = Vec::new();
		if is_or_association {
			association = BranchedPathAssociation::Or;
			let mut previous_index = 0;

			parenthesis_counter = 0;
			for (index, character) in input.chars().enumerate() {
				match character {
					'(' => parenthesis_counter += 1,
					')' => parenthesis_counter -= 1,
					'|' => if parenthesis_counter == 0 {
						let current_branch = &input[previous_index..index];
						segments.push(try_branch_path_segment_from_string(current_branch)?);

						previous_index = index + 1;
					},
					_ => (),
				}
			}
			let last_segment_string = &input[previous_index..];
			segments.push(try_branch_path_segment_from_string(last_segment_string)?);
		} else {
			let mut previous_index = 0;
			while previous_index < input.len() {
				if let Some(open_parenthesis) = input[previous_index..].find('(') {
					let close_parenthesis = find_matching_close_parenthesis_position(&input[previous_index+open_parenthesis+1..]).ok_or("could not find matching close parenthesis")?;
					let previous_branch_string = &input[previous_index..previous_index+open_parenthesis];
					if !previous_branch_string.is_empty() {
						segments.push(try_branch_path_segment_from_string(previous_branch_string)?);
					}
					let branch_string = &input[previous_index+open_parenthesis+1..previous_index+open_parenthesis+1+close_parenthesis];
					segments.push(try_branch_path_segment_from_string(branch_string)?);

					previous_index = previous_index + open_parenthesis + close_parenthesis + 2;
				} else {
					let branch_string = &input[previous_index..];
					if !branch_string.is_empty() {
						segments.push(try_branch_path_segment_from_string(branch_string)?);
					}
					previous_index = input.len();
				}
			}
		}
		Ok(Self { association, segments })
	}
}

fn try_branch_path_segment_from_string(branch_string: &str) -> Result<BranchedPathSegment, &'static str> {
	if branch_string.is_empty() {
		Ok(BranchedPathSegment::Empty)
	} else if branch_string.contains('(') || branch_string.contains('|') {
		Ok(BranchedPathSegment::Subpath(BranchedPath::from_str(branch_string)?))
	} else {
		Ok(BranchedPathSegment::Steps(branch_string.chars().map(Direction::try_from).collect::<Result<Vec<Direction>, &'static str>>()?))
	}
}

fn find_matching_close_parenthesis_position(string: &str) -> Option<usize> {
	let mut parenthesis_counter = 1;
	for (index, character) in string.chars().enumerate() {
		match character {
			'(' => parenthesis_counter += 1,
			')' => {
				parenthesis_counter -= 1;
				if parenthesis_counter < 1 {
					return Some(index)
				}
			}
			_ => ()
		}
	}
	None
}

#[derive(Clone)]
pub enum BaseCase {
	Room,
	Door,
	Wall,
}

pub struct Base {
	cases: Vec<BaseCase>,
	width: usize,
	height: usize,
	start: (usize, usize),
}

impl Base {
	pub fn from_branched_path(branched_path: BranchedPath) -> Self {
		use std::collections::HashMap;

		let mut cases_buffer = HashMap::new();
		cases_buffer.insert((0, 0), BaseCase::Room);

		for path in branched_path.get_paths() {
			let mut current_position = (0, 0);
			for direction in path {
				let offset = direction.offset();
				current_position.0 += offset.0;
				current_position.1 += offset.1;
				cases_buffer.insert(current_position, BaseCase::Door);
				current_position.0 += offset.0;
				current_position.1 += offset.1;
				cases_buffer.insert(current_position, BaseCase::Room);

			}
		}

		let (min_x, max_x, min_y, max_y) = cases_buffer.keys().fold((i32::MAX, i32::MIN, i32::MAX, i32::MIN), |acc, position|
			(
				std::cmp::min(acc.0, position.0),
				std::cmp::max(acc.1, position.0),
				std::cmp::min(acc.2, position.1),
				std::cmp::max(acc.3, position.1),
			)
		);

		let width = (max_x - min_x) as usize + 3;
		let height = (max_y - min_y) as usize + 3;

		let mut cases = vec![BaseCase::Wall; width * height];
		for (position, case) in cases_buffer {
			let x = (position.0 - min_x + 1) as usize;
			let y = (position.1 - min_y + 1) as usize;
			cases[x + width * y] = case;
		}

		Self { cases, width, height, start: (-min_x as usize + 1, -min_y as usize + 1) }
	}

	#[inline]
	fn get_case(&self, x: i32, y: i32) -> &BaseCase {
		&self.cases[x as usize + self.width * y as usize]
	}
}

impl std::fmt::Display for Base {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		for y in 0..self.height {
			for x in 0..self.width {
				write!(f, "{}",
				match self.cases[x + self.width * y] {
					BaseCase::Room => '.',
					BaseCase::Wall => '#',
					BaseCase::Door => if x % 2 == 1 { '-' } else { '|' },
				})?;
			}
			writeln!(f)?;
		}
		Ok(())
	}
}

#[derive(Clone)]
pub struct RoomLocation {
	pub x: i32,
	pub y: i32,
	pub distance: i32
}

pub fn find_rooms_shortest_distance(base: &Base) -> Vec<RoomLocation> {
	let mut result = Vec::new();
	for y in 0..base.height {
		for x in 0..base.width {
			let case = &base.cases[x + y * base.width];
			if !matches!(case, BaseCase::Room) {
				continue;
			}
			println!("w: {} h {} {}, {}", base.width, base.height, x, y);
			let current_path = room_shortest_path(base, (base.start.0 as i32, base.start.1 as i32), (x as i32, y as i32));
			result.push(RoomLocation { x: x as i32, y: y as i32, distance: current_path.len() as i32 });
		}
	}
	result
}

pub fn find_furthest_room(locations: &[RoomLocation]) -> RoomLocation {
	locations.iter().max_by_key(|location| location.distance).unwrap().clone()
}

#[derive(Eq, PartialEq, Hash)]
struct ShortestPathState {
	rooms: Vec<(i32, i32)>
}

impl std::cmp::Ord for ShortestPathState {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		other.rooms.len().cmp(&self.rooms.len())
	}
}

impl std::cmp::PartialOrd for ShortestPathState {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

fn get_rooms_positions(base: &Base, current_position: (i32, i32)) -> Vec<(i32, i32)> {
	let mut result = vec![];
	if matches!(base.get_case(current_position.0 + 1, current_position.1), BaseCase::Door) {
		result.push((current_position.0 + 2, current_position.1));
	}
	if matches!(base.get_case(current_position.0 - 1, current_position.1), BaseCase::Door) {
		result.push((current_position.0 - 2, current_position.1));
	}
	if matches!(base.get_case(current_position.0, current_position.1 + 1), BaseCase::Door) {
		result.push((current_position.0, current_position.1 + 2));
	}
	if matches!(base.get_case(current_position.0, current_position.1 - 1), BaseCase::Door) {
		result.push((current_position.0, current_position.1 - 2));
	}
	result
}

fn room_shortest_path(base: &Base, start: (i32, i32), target: (i32, i32)) -> Vec<(i32, i32)> {
	use std::collections::BinaryHeap;

	let mut heap = BinaryHeap::new();
	for position in get_rooms_positions(base, start) {
		heap.push(ShortestPathState { rooms: vec![position] });
	}
	while let Some(state) = heap.pop() {
		let current_position = *state.rooms.iter().last().unwrap();
		if current_position == target {
			return state.rooms;
		}

		for direction in get_rooms_positions(base, current_position).into_iter().filter(|position| !state.rooms.contains(position)) {
			let new_state = ShortestPathState { rooms: state.rooms.iter().copied().chain(std::iter::once(direction)).collect() };
			heap.push(new_state)
		}
	}
	panic!("shortest path is not found");
}

#[cfg(test)]
mod tests {
	use std::str::FromStr;
	use super::{BranchedPath, Base, find_furthest_room, find_rooms_shortest_distance};

	fn assert_can_find_furthest_room(input: &str, expected_doors_count: usize) {
		let path = BranchedPath::from_str(input).expect("could not load path");
		let base = Base::from_branched_path(path);
		assert_eq!(find_furthest_room(&find_rooms_shortest_distance(&base)).distance, expected_doors_count as i32);
	}

	#[test]
	fn test_find_furthest_room() {
		assert_can_find_furthest_room("WNE", 3);
		assert_can_find_furthest_room("ENWWW(NEEE|SSE(EE|N))", 10);
		assert_can_find_furthest_room("ENNWSWW(NEWS|)SSSEEN(WNSE|)EE(SWEN|)NNN", 18);
		assert_can_find_furthest_room("ESSWWN(E|NNENN(EESS(WNSE|)SSS|WWWSSSSE(SW|NNNE)))", 23);
		assert_can_find_furthest_room("WSSEESWWWNW(S|NENNEEEENN(ESSSSW(NWSW|SSEN)|WSWWN(E|WWS(E|SS))))", 31);
	}
}
