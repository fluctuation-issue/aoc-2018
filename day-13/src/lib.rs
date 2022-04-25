use std::cell::RefCell;
use std::collections::HashMap;

#[derive(Clone)]
pub enum MapCase {
	VerticalLine,
	HorizontalLine,
	Intersection,
	CornerToUpRight,
	CornerToUpLeft,
	Empty,
}

impl std::convert::TryFrom<char> for MapCase {
	type Error = &'static str;
	fn try_from(character: char) -> Result<Self, Self::Error> {
		match character {
			'|' => Ok(Self::VerticalLine),
			'-' => Ok(Self::HorizontalLine),
			'+' => Ok(Self::Intersection),
			'/' => Ok(Self::CornerToUpRight),
			'\\' => Ok(Self::CornerToUpLeft),
			' ' => Ok(Self::Empty),
			_ => Err("invalid character to parse map case"),
		}
	}
}

impl std::fmt::Display for MapCase {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::VerticalLine => write!(f, "|"),
			Self::HorizontalLine => write!(f, "-"),
			Self::Intersection => write!(f, "+"),
			Self::CornerToUpRight => write!(f, "/"),
			Self::CornerToUpLeft => write!(f, "\\"),
			Self::Empty => write!(f, " "),
		}
	}
}

#[derive(Eq, PartialEq, Hash, Clone, Debug)]
pub enum Direction {
	Up,
	Down,
	Right,
	Left,
}

impl Direction {
	fn right(&self) -> Self {
		match self {
			Self::Up => Self::Right,
			Self::Right => Self::Down,
			Self::Down => Self::Left,
			Self::Left => Self::Up,
		}
	}

	fn left(&self) -> Self {
		match self {
			Self::Up => Self::Left,
			Self::Left => Self::Down,
			Self::Down => Self::Right,
			Self::Right => Self::Up,
		}
	}
}

struct Cart {
	direction: Direction,
	turn_policy: RefCell<Box<dyn CartTurnPolicy>>,
}

trait CartTurnPolicy {
	fn direction_to_take(&mut self, cart: &Cart) -> Direction;
}

#[derive(Default)]
struct ToggleCartTurnPolicy {
	counter: usize,
}

impl CartTurnPolicy for ToggleCartTurnPolicy {
	fn direction_to_take(&mut self, cart: &Cart) -> Direction {
		let result = match self.counter % 3 {
			0 => cart.direction.left(),
			1 => cart.direction.clone(),
			2 => cart.direction.right(),
			_ => unreachable!(),
		};
		self.counter += 1;
		result
	}
}

pub struct Map {
	width: usize,
	cases: Vec<MapCase>,
	carts: HashMap<(usize, usize), Cart>,
}

impl Map {
	fn get_new_position_for_direction(
		position: (usize, usize),
		direction: &Direction,
	) -> (usize, usize) {
		match direction {
			Direction::Up => (position.0, position.1 - 1),
			Direction::Down => (position.0, position.1 + 1),
			Direction::Right => (position.0 + 1, position.1),
			Direction::Left => (position.0 - 1, position.1),
		}
	}

	pub fn try_from_lines<S: AsRef<str>, I: std::iter::Iterator<Item = S>>(
		lines: I,
	) -> Result<Self, &'static str> {
		fn cart_with_direction(direction: Direction) -> Cart {
			Cart {
				direction,
				turn_policy: RefCell::new(Box::new(ToggleCartTurnPolicy::default())),
			}
		}

		let mut height = 0;
		let mut width = 0;
		let mut rows = Vec::new();
		let mut carts = HashMap::new();
		for line in lines {
			height += 1;
			let y = height - 1;
			width = std::cmp::max(width, line.as_ref().len());

			let row = line
				.as_ref()
				.chars()
				.enumerate()
				.map(|(x, character)| match character {
					'<' => {
						carts.insert((x, y), cart_with_direction(Direction::Left));
						Ok(MapCase::HorizontalLine)
					}
					'>' => {
						carts.insert((x, y), cart_with_direction(Direction::Right));
						Ok(MapCase::HorizontalLine)
					}
					'v' => {
						carts.insert((x, y), cart_with_direction(Direction::Down));
						Ok(MapCase::VerticalLine)
					}
					'^' => {
						carts.insert((x, y), cart_with_direction(Direction::Up));
						Ok(MapCase::VerticalLine)
					}
					_ => character.try_into(),
				})
				.collect::<Result<Vec<MapCase>, _>>()?;
			rows.push(row);
		}
		let mut cases = vec![MapCase::Empty; width * height];
		for (y, row) in rows.into_iter().enumerate() {
			for (x, case) in row.into_iter().enumerate() {
				cases[x + y * width] = case;
			}
		}
		Ok(Self {
			width,
			carts,
			cases,
		})
	}

	#[inline]
	fn get_case(&self, x: usize, y: usize) -> &MapCase {
		&self.cases[x + y * self.width]
	}

	pub fn tick(&mut self) -> Vec<Collision> {
		let mut cart_positions = self.carts.keys().copied().collect::<Vec<(usize, usize)>>();
		cart_positions.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
		cart_positions
			.into_iter()
			.filter_map(|position| self.update_cart_with_position(position))
			.collect()
	}

	fn update_cart_with_position(&mut self, position: (usize, usize)) -> Option<Collision> {
		let current_case = self.get_case(position.0, position.1).clone();
		let mut cart = self.carts.remove(&position)?;
		match current_case {
			MapCase::Intersection => {
				let new_direction = cart.turn_policy.borrow_mut().direction_to_take(&cart);
				cart.direction = new_direction;
			}
			MapCase::VerticalLine | MapCase::HorizontalLine => (),
			MapCase::CornerToUpLeft => {
				let new_direction = match cart.direction {
					Direction::Up => Direction::Left,
					Direction::Left => Direction::Up,
					Direction::Right => Direction::Down,
					Direction::Down => Direction::Right,
				};
				cart.direction = new_direction;
			}
			MapCase::CornerToUpRight => {
				let new_direction = match cart.direction {
					Direction::Up => Direction::Right,
					Direction::Right => Direction::Up,
					Direction::Left => Direction::Down,
					Direction::Down => Direction::Left,
				};
				cart.direction = new_direction;
			}
			MapCase::Empty => panic!("cart should not have gotten out of tracks"),
		}
		self.move_cart_from_start_position(cart, position)
	}

	fn move_cart_from_start_position(
		&mut self,
		cart: Cart,
		start_position: (usize, usize),
	) -> Option<Collision> {
		let position = Self::get_new_position_for_direction(start_position, &cart.direction);

		if let std::collections::hash_map::Entry::Vacant(vacant_entry) = self.carts.entry(position)
		{
			vacant_entry.insert(cart);
			None
		} else {
			self.carts.remove(&position);
			Some(Collision {
				x: position.0,
				y: position.1,
			})
		}
	}

	#[inline]
	pub fn carts_len(&self) -> usize {
		self.carts.len()
	}

	pub fn get_cart_positions(&self) -> Vec<(usize, usize)> {
		self.carts.keys().copied().collect()
	}
}

#[derive(Debug, PartialEq, Eq)]
pub struct Collision {
	pub x: usize,
	pub y: usize,
}
