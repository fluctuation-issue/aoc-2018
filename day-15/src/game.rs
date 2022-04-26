use std::collections::{HashMap, HashSet};

use point::Point2d as Point;

const ATTACK_POWER: i32 = 3;
const INITIAL_HEALTH_POINTS: i32 = 200;

#[derive(Clone)]
pub enum Case {
	Empty,
	Wall,
	Unit,
}

#[derive(Eq, PartialEq, Clone, Debug)]
pub struct Unit {
	health_points: i32,
	attack_power: i32,
}

impl Default for Unit {
	fn default() -> Self {
		Self {
			health_points: INITIAL_HEALTH_POINTS,
			attack_power: ATTACK_POWER,
		}
	}
}

impl Unit {
	pub fn get_health_points(&self) -> i32 {
		self.health_points
	}

	pub fn attacks(&self, other: &mut Self) {
		other.health_points -= self.attack_power;
	}

	pub fn is_alive(&self) -> bool {
		self.health_points > 0
	}
}

enum UnitAction {
	Move,
	Attack,
}

#[derive(Eq, PartialEq, Debug, Clone)]
pub enum Winner {
	Elves,
	Goblins,
}

#[derive(Clone)]
pub struct Game {
	width: usize,
	height: usize,
	grid: Vec<Case>,
	elves: HashMap<Point<usize>, Unit>,
	goblins: HashMap<Point<usize>, Unit>,
}

impl<'a> std::convert::TryFrom<&'a [char]> for Game {
	type Error = &'static str;
	fn try_from(characters: &'a [char]) -> Result<Self, Self::Error> {
		let mut width = 0;
		let mut x = 0;
		let mut height = 0;
		let mut goblins = HashMap::new();
		let mut elves = HashMap::new();
		let mut rows = Vec::new();
		let mut row = Vec::new();

		for character in characters {
			let case = match character {
				'#' => Ok(Case::Wall),
				'.' => Ok(Case::Empty),
				'G' => {
					goblins.insert(Point::new(x, height), Unit::default());
					Ok(Case::Unit)
				}
				'E' => {
					elves.insert(Point::new(x, height), Unit::default());
					Ok(Case::Unit)
				}
				'\n' => {
					rows.push(row);
					row = Vec::new();
					height += 1;
					width = std::cmp::max(width, x);
					x = 0;
					continue;
				}
				_ => Err("character unknown"),
			}?;
			row.push(case);
			x += 1;
		}
		rows.push(row);
		height += 1;

		let mut grid = Vec::with_capacity(width * height);
		for row in rows.into_iter() {
			let row_len = row.len();
			for case in row.into_iter() {
				grid.push(case);
			}
			for _ in row_len..width {
				grid.push(Case::Empty);
			}
		}
		Ok(Self {
			width,
			height,
			grid,
			elves,
			goblins,
		})
	}
}

fn compare_points_reading_order(lhs: &Point<usize>, rhs: &Point<usize>) -> std::cmp::Ordering {
	lhs.cmp(rhs)
}

impl Game {
	pub fn set_elves_power_attack(&mut self, attack: i32) {
		for elf_unit in self.elves.values_mut() {
			elf_unit.attack_power = attack;
		}
	}

	#[inline]
	fn get_case(&self, x: usize, y: usize) -> &Case {
		&self.grid[x + self.width * y]
	}

	#[inline]
	fn set_case(&mut self, position: &Point<usize>, case: Case) {
		self.grid[position.x + self.width * position.y] = case;
	}

	pub fn winner(&self) -> Option<Winner> {
		if self.elves.is_empty() {
			Some(Winner::Goblins)
		} else if self.goblins.is_empty() {
			Some(Winner::Elves)
		} else {
			None
		}
	}

	pub fn ended(&self) -> bool {
		self.winner().is_some()
	}

	/// returns the winner and whether the round is complete
	pub fn round(&mut self) -> Option<(Winner, bool)> {
		// already ended
		if self.winner().is_some() {
			return None;
		}

		if let Some(winner) = self.perform_units_actions(&[UnitAction::Move, UnitAction::Attack]) {
			Some((winner, false))
		} else {
			self.winner().map(|winner| (winner, true))
		}
	}

	/// returns a winner if the round is incomplete
	fn perform_units_actions(&mut self, actions: &[UnitAction]) -> Option<Winner> {
		let turns = self.get_units_turns();
		let turns_count = turns.len();
		for (turn_index, (position, is_elf)) in turns.into_iter().enumerate() {
			self.perform_unit_action(actions, position, is_elf);
			if let Some(winner) = self.winner() {
				if turn_index + 1 < turns_count {
					return Some(winner);
				}
			}
		}
		None
	}

	fn perform_unit_action(
		&mut self,
		actions: &[UnitAction],
		mut position: Point<usize>,
		is_elf: bool,
	) {
		for action in actions {
			match action {
				UnitAction::Move => position = self.move_unit(position, is_elf).unwrap_or(position),
				UnitAction::Attack => self.perform_attack(position, is_elf),
			}
		}
	}

	fn get_units_turns(&self) -> Vec<(Point<usize>, bool)> {
		let goblins_positions = self
			.get_goblins_positions()
			.into_iter()
			.map(|position| (position, false));
		let elves_positions = self
			.get_elves_positions()
			.into_iter()
			.map(|position| (position, true));
		let mut all_positions = goblins_positions.chain(elves_positions).collect::<Vec<_>>();
		all_positions.sort_by(|a, b| compare_points_reading_order(&a.0, &b.0));
		all_positions
	}

	fn move_unit(&mut self, position: Point<usize>, is_elf: bool) -> Option<Point<usize>> {
		let ennemies_positions = if is_elf {
			self.get_goblins_positions()
		} else {
			self.get_elves_positions()
		};

		if let Some(new_position) = self.get_unit_new_position(&position, &ennemies_positions) {
			if let Some(unit) = if is_elf {
				self.elves.remove(&position)
			} else {
				self.goblins.remove(&position)
			} {
				self.set_case(&position, Case::Empty);
				self.set_case(&new_position, Case::Unit);
				let target = if is_elf {
					&mut self.elves
				} else {
					&mut self.goblins
				};
				target.insert(new_position, unit);
				return Some(new_position);
			}
		}
		None
	}

	fn perform_attack(&mut self, position: Point<usize>, is_elf: bool) {
		let current_unit = match if is_elf {
			self.elves.get(&position)
		} else {
			self.goblins.get(&position)
		} {
			Some(unit) => unit.clone(),
			None => return,
		};

		let ennemies_positions = if is_elf {
			self.get_goblins_positions()
		} else {
			self.get_elves_positions()
		};

		let ennemies_positions_in_range = self
			.get_ennemies_positions_in_range(position, &ennemies_positions)
			.map(Clone::clone);

		if let Some(target_position) =
			ennemies_positions_in_range.min_by(|position_a, position_b| {
				let ennemy_a = if is_elf {
					self.goblins.get(position_a).unwrap()
				} else {
					self.elves.get(position_a).unwrap()
				};
				let ennemy_b = if is_elf {
					self.goblins.get(position_b).unwrap()
				} else {
					self.elves.get(position_b).unwrap()
				};
				ennemy_a
					.health_points
					.cmp(&ennemy_b.health_points)
					.then_with(|| compare_points_reading_order(position_a, position_b))
			})
		{
			let mut target_ennemy = if is_elf {
				self.goblins.remove(&target_position).unwrap()
			} else {
				self.elves.remove(&target_position).unwrap()
			};
			current_unit.attacks(&mut target_ennemy);
			if target_ennemy.is_alive() {
				if is_elf {
					self.goblins.insert(target_position, target_ennemy);
				} else {
					self.elves.insert(target_position, target_ennemy);
				}
			} else {
				self.set_case(&target_position, Case::Empty);
			}
		}
	}

	pub fn get_goblins(&self) -> Vec<Unit> {
		self.goblins.values().map(Clone::clone).collect()
	}

	fn get_goblins_positions(&self) -> Vec<Point<usize>> {
		self.goblins.keys().copied().collect()
	}

	pub fn get_elves(&self) -> Vec<Unit> {
		self.elves.values().map(Clone::clone).collect()
	}

	fn get_elves_positions(&self) -> Vec<Point<usize>> {
		self.elves.keys().copied().collect()
	}

	#[inline]
	fn are_coordinates_valid(&self, position: Point<usize>) -> bool {
		position.x < self.width && position.y < self.height
	}

	fn are_neighbours(&self, position: Point<usize>, target: Point<usize>) -> bool {
		if !self.are_coordinates_valid(position) || !self.are_coordinates_valid(target) {
			return false;
		}
		position.taxicab_distance_to(&target) == 1
	}

	fn get_neighbours(
		&self,
		position: Point<usize>,
	) -> impl std::iter::Iterator<Item = Point<usize>> {
		if !self.are_coordinates_valid(position) {
			vec![].into_iter()
		} else {
			let mut result = Vec::new();
			if position.x > 0 {
				result.push(Point::new(position.x - 1, position.y));
			}
			if position.x + 1 < self.width {
				result.push(Point::new(position.x + 1, position.y));
			}
			if position.y > 0 {
				result.push(Point::new(position.x, position.y - 1));
			}
			if position.y + 1 < self.height {
				result.push(Point::new(position.x, position.y + 1));
			}
			result.into_iter()
		}
	}

	fn get_ennemies_positions_in_range<'a>(
		&'a self,
		unit_position: Point<usize>,
		ennemies_positions: &'a [Point<usize>],
	) -> impl std::iter::Iterator<Item = &'a Point<usize>> {
		ennemies_positions
			.iter()
			.filter(move |ennemy_position| self.are_neighbours(unit_position, **ennemy_position))
	}

	fn is_unit_in_range(
		&self,
		unit_position: Point<usize>,
		ennemies_positions: &[Point<usize>],
	) -> bool {
		self.get_ennemies_positions_in_range(unit_position, ennemies_positions)
			.next()
			.is_some()
	}

	fn get_ennemy_adjacent_free_cases(
		&self,
		ennemies_positions: &[Point<usize>],
	) -> HashSet<Point<usize>> {
		let mut result = HashSet::new();
		for position in ennemies_positions {
			result.extend(self.get_neighbours(*position).filter(|neighbour| {
				matches!(self.get_case(neighbour.x, neighbour.y), Case::Empty)
			}));
		}
		result
	}

	/// Expected behaviour:
	/// ̀̀```txt
	/// if unit is in range
	///      stop
	/// else
	///      get in range ennemy cases
	///      get reachable ennemy cases
	///      get nearest ennemy cases
	///      chose ennemy case
	///      take single step towars ennemy case
	/// ```
	fn get_unit_new_position(
		&self,
		position: &Point<usize>,
		ennemies: &[Point<usize>],
	) -> Option<Point<usize>> {
		if self.is_unit_in_range(*position, ennemies) {
			None
		} else {
			let in_range_ennemy_cases = self.get_ennemy_adjacent_free_cases(ennemies);
			let case_distances = self.get_case_distances(*position);
			let in_range_ennemy_cases_by_distance: HashMap<i32, Vec<Point<usize>>> =
				in_range_ennemy_cases.into_iter().fold(
					HashMap::new(),
					|mut acc, current_position| {
						let current_distance =
							case_distances[current_position.x + current_position.y * self.width];
						if current_distance < 0 {
							return acc;
						}
						match acc.get_mut(&current_distance) {
							Some(positions) => (*positions).push(current_position),
							None => {
								acc.insert(current_distance, vec![current_position]);
							}
						}
						acc
					},
				);
			let nearest_ennemy_cases = in_range_ennemy_cases_by_distance
				.into_iter()
				.min_by_key(|(distance, _)| *distance)?;
			let chosen_ennemy_case = nearest_ennemy_cases
				.1
				.into_iter()
				.min_by(compare_points_reading_order)?;
			let case_distances = self.get_case_distances(chosen_ennemy_case);
			let possible_steps = self.get_neighbours(*position).filter_map(|step_case| {
				let distance = case_distances[step_case.x + step_case.y * self.width];
				if matches!(self.get_case(step_case.x, step_case.y), Case::Empty) && distance > -1 {
					Some((distance, step_case))
				} else {
					None
				}
			});
			Some(
				possible_steps
					.min_by(|a, b| {
						a.0.cmp(&b.0)
							.then_with(|| compare_points_reading_order(&a.1, &b.1))
					})?
					.1,
			)
		}
	}

	fn get_case_distances(&self, from: Point<usize>) -> Vec<i32> {
		let mut case_distances = vec![-1; self.width * self.height];
		let mut checked = HashSet::new();
		checked.insert(from);
		let mut positions_to_check = vec![from];
		let mut current_cost = 0;
		while !positions_to_check.is_empty() {
			let mut new_to_check = Vec::new();
			for current_position in positions_to_check {
				case_distances[current_position.x + current_position.y * self.width] = current_cost;

				let new_neighbours = self
					.get_neighbours(current_position)
					.filter(|neighbour| {
						!checked.contains(neighbour)
							&& matches!(self.get_case(neighbour.x, neighbour.y), Case::Empty)
					})
					.collect::<Vec<_>>();
				for new_neighbour in new_neighbours {
					checked.insert(new_neighbour);
					new_to_check.push(new_neighbour);
				}
			}
			current_cost += 1;
			positions_to_check = new_to_check;
		}
		case_distances
	}
}

impl std::fmt::Display for Game {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		for y in 0..self.height {
			let mut line_units = Vec::new();

			for x in 0..self.width {
				let position = Point::new(x, y);
				if let Some(elf) = self.elves.get(&position) {
					line_units.push(('E', elf.clone()));
					write!(f, "E")?;
				} else if let Some(goblin) = self.goblins.get(&position) {
					line_units.push(('G', goblin.clone()));
					write!(f, "G")?;
				} else {
					write!(
						f,
						"{}",
						match self.get_case(x, y) {
							Case::Wall => '#',
							Case::Empty => '.',
							Case::Unit => unreachable!("unit should have been treated"),
						}
					)?;
				}
			}

			if !line_units.is_empty() {
				let units_health_points_summary = line_units
					.into_iter()
					.map(|(unit_kind_character, unit)| {
						format!("{}({})", unit_kind_character, unit.health_points)
					})
					.collect::<Vec<_>>()
					.join(", ");
				writeln!(f, "    {}", units_health_points_summary)?;
			} else {
				writeln!(f)?;
			}
		}
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use std::collections::{HashMap, HashSet};

	use super::{compare_points_reading_order, Game, Point, Unit, UnitAction, Winner};

	#[test]
	fn test_compare_points_reading_order() {
		assert_eq!(
			compare_points_reading_order(&Point::new(2, 3), &Point::new(2, 3)),
			std::cmp::Ordering::Equal
		);
		assert_eq!(
			compare_points_reading_order(&Point::new(2, 3), &Point::new(2, 2)),
			std::cmp::Ordering::Greater
		);
		assert_eq!(
			compare_points_reading_order(&Point::new(2, 3), &Point::new(0, 3)),
			std::cmp::Ordering::Greater
		);
		assert_eq!(
			compare_points_reading_order(&Point::new(2, 3), &Point::new(4, 3)),
			std::cmp::Ordering::Less
		);
		assert_eq!(
			compare_points_reading_order(&Point::new(2, 3), &Point::new(1, 4)),
			std::cmp::Ordering::Less
		);
	}

	const TEST_MOVE_GRID: &str = r#"#######
#E..G.#
#...#.#
#.G.#G#
#######"#;

	fn points_from(points: &[(usize, usize)]) -> Vec<Point<usize>> {
		points
			.iter()
			.copied()
			.map(|(x, y)| Point::new(x, y))
			.collect()
	}

	fn parse_game(string: &str) -> Game {
		Game::try_from(string.chars().collect::<Vec<char>>().as_slice())
			.expect("could not parse game")
	}

	fn get_test_game() -> Game {
		parse_game(TEST_MOVE_GRID)
	}
	fn assert_game_has_positions(game: &Game, string: &str) {
		fn parse_positions(string: &str) -> (HashSet<Point<usize>>, HashSet<Point<usize>>) {
			let mut elves = HashSet::new();
			let mut goblins = HashSet::new();
			let mut x = 0;
			let mut y = 0;
			for character in string.chars() {
				match character {
					'\n' => {
						y += 1;
						x = 0;
						continue;
					}
					'G' => {
						goblins.insert(Point::new(x, y));
					}
					'E' => {
						elves.insert(Point::new(x, y));
					}
					_ => (),
				}
				x += 1;
			}
			(elves, goblins)
		}

		let elves_positions = game
			.get_elves_positions()
			.into_iter()
			.collect::<HashSet<_>>();
		let goblins_positions = game
			.get_goblins_positions()
			.into_iter()
			.collect::<HashSet<_>>();
		let (expected_elves_positions, expected_goblins_positions) = parse_positions(string);
		assert_eq!(elves_positions, expected_elves_positions);
		assert_eq!(goblins_positions, expected_goblins_positions);
	}

	#[test]
	fn get_neighbours_invalid_coordinates() {
		let game = get_test_game();
		assert_eq!(
			game.get_neighbours(Point::new(usize::MAX, usize::MAX))
				.next(),
			None
		);
	}

	#[test]
	fn get_neighbours_border() {
		let game = get_test_game();
		let neighbours = game
			.get_neighbours(Point::new(0, 1))
			.collect::<HashSet<_>>();
		let expected = points_from(&[(0, 0), (1, 1), (0, 2)])
			.into_iter()
			.collect::<HashSet<_>>();
		assert_eq!(neighbours, expected);
	}

	#[test]
	fn get_neighbours() {
		let game = get_test_game();
		let neighbours = game
			.get_neighbours(Point::new(3, 2))
			.collect::<HashSet<_>>();
		let expected = points_from(&[(3, 1), (2, 2), (4, 2), (3, 3)])
			.into_iter()
			.collect::<HashSet<_>>();
		assert_eq!(neighbours, expected);
	}

	#[test]
	fn test_is_unit_in_range() {
		let game = get_test_game();
		assert!(!game.is_unit_in_range(Point::new(0, 0), &[]));
		assert!(!game.is_unit_in_range(Point::new(0, 0), &points_from(&[(5, 2), (0, 3), (4, 0)])));
		assert!(game.is_unit_in_range(Point::new(0, 0), &points_from(&[(0, 1)])));
	}

	#[test]
	fn test_get_ennemies_adjacent_free_cases() {
		let game = get_test_game();
		let expected = points_from(&[(3, 1), (5, 1), (2, 2), (5, 2), (1, 3), (3, 3)])
			.into_iter()
			.collect::<HashSet<Point<usize>>>();
		let goblins_positions = game.get_goblins_positions();
		assert_eq!(
			game.get_ennemy_adjacent_free_cases(&goblins_positions),
			expected
		);
	}

	#[test]
	fn test_get_unit_new_position() {
		let game = get_test_game();
		let elf_position = Point::new(1, 1);
		let goblins_positions = game.get_goblins_positions();
		assert_eq!(
			game.get_unit_new_position(&elf_position, &goblins_positions),
			Some(Point::new(2, 1))
		);
	}

	#[test]
	fn test_move_units() {
		let mut game = parse_game(
			r#"#########
#G..G..G#
#.......#
#.......#
#G..E..G#
#.......#
#.......#
#G..G..G#
#########"#,
		);

		// initial state
		println!("TESTING MOVE INITIAL\n{}", game);
		assert_game_has_positions(
			&game,
			r#"#########
#G..G..G#
#.......#
#.......#
#G..E..G#
#.......#
#.......#
#G..G..G#
#########"#,
		);

		// after 1 round
		game.perform_units_actions(&[UnitAction::Move]);
		println!("TESTING MOVE ROUND 1\n{}", game);
		assert_game_has_positions(
			&game,
			r#"#########
#.G...G.#
#...G...#
#...E..G#
#.G.....#
#.......#
#G..G..G#
#.......#
#########"#,
		);

		// after 2 rounds
		game.perform_units_actions(&[UnitAction::Move]);
		println!("TESTING MOVE ROUND 2\n{}", game);
		assert_game_has_positions(
			&game,
			r#"#########
#..G.G..#
#...G...#
#.G.E.G.#
#.......#
#G..G..G#
#.......#
#.......#
#########"#,
		);

		// after 3 rounds
		game.perform_units_actions(&[UnitAction::Move]);
		println!("TESTING MOVE ROUND 3\n{}", game);
		assert_game_has_positions(
			&game,
			r#"#########
#.......#
#..GGG..#
#..GEG..#
#G..G...#
#......G#
#.......#
#.......#
#########"#,
		);

		// after 4 rounds
		game.perform_units_actions(&[UnitAction::Move]);
		println!("TESTING MOVE ROUND 4\n{}", game);
		assert_game_has_positions(
			&game,
			r#"#########
#.......#
#..GGG..#
#..GEG..#
#G..G...#
#......G#
#.......#
#.......#
#########"#,
		);
	}

	#[test]
	fn test_attack() {
		fn parse_goblins(input: &[((usize, usize), i32)]) -> HashMap<Point<usize>, Unit> {
			input
				.iter()
				.map(|(position, health_points)| {
					(
						Point::new(position.0, position.1),
						Unit {
							attack_power: 3,
							health_points: *health_points,
						},
					)
				})
				.collect()
		}

		let mut game = parse_game(
			r#"G....
..G..
..EG.
..G..
...G."#,
		);
		let goblins = parse_goblins(&[
			((0, 0), 9),
			((2, 1), 4),
			((3, 2), 2),
			((2, 3), 2),
			((3, 4), 1),
		]);
		game.goblins = goblins;

		let expected = parse_goblins(&[((0, 0), 9), ((2, 1), 4), ((2, 3), 2), ((3, 4), 1)]);
		game.perform_units_actions(&[UnitAction::Attack]);
		assert_eq!(game.goblins, expected);
	}

	#[test]
	fn test_round() {
		let mut game = parse_game(
			r#"#######
#.G...#
#...EG#
#.#.#G#
#..G#E#
#.....#
#######"#,
		);

		// round 1
		assert_eq!(game.round(), None);
		assert_game_has_positions(
			&game,
			r#"#######
#..G..#
#...EG#
#.#G#G#
#...#E#
#.....#
#######"#,
		);

		// round 2
		assert_eq!(game.round(), None);
		assert_game_has_positions(
			&game,
			r#"#######
#...G.#
#..GEG#
#.#.#G#
#...#E#
#.....#
#######"#,
		);

		for _ in 2..46 {
			assert_eq!(game.round(), None);
		}
		// round 47
		assert_eq!(game.round(), Some((Winner::Goblins, true)));
	}
}
