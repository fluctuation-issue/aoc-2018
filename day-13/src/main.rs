use day_13::{Collision, Map};

fn part_1<S: AsRef<str>>(lines: &[S]) -> Result<Collision, &'static str> {
	let mut map = Map::try_from_lines(lines.iter())?;
	let mut first_collision = Option::None;
	while first_collision.is_none() {
		first_collision = map.tick().into_iter().next();
	}
	first_collision.ok_or("did not find first collision")
}

fn part_2<S: AsRef<str>>(lines: &[S]) -> Result<(usize, usize), &'static str> {
	let mut map = Map::try_from_lines(lines.iter())?;
	while map.carts_len() > 0 {
		map.tick();
		if map.carts_len() == 1 {
			return Ok(map.get_cart_positions()[0]);
		}
	}
	Err("did not find last cart position")
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines_to_vec()?;

	let first_collision = part_1(&lines)?;
	println!(
		"first collisions occurrs at position: {}",
		aoc_utils::output::highlight(format!("{},{}", first_collision.x, first_collision.y))
	);

	let last_cart_position = part_2(&lines)?;
	println!(
		"last cart position: {}",
		aoc_utils::output::highlight(format!("{},{}", last_cart_position.0, last_cart_position.1))
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{part_1, part_2};
	use day_13::Collision;

	#[test]
	fn test_part_1() {
		aoc_utils::test::assert_solution_from_example(
			|lines| Ok(part_1(&lines.collect::<std::io::Result<Vec<String>>>()?)?),
			aoc_utils::test::ExampleInputFilePath::Version(1),
			Collision { x: 7, y: 3 },
		)
		.expect("could not run example for part 1");
	}

	#[test]
	fn test_part_2() {
		aoc_utils::test::assert_solution_from_example(
			|lines| Ok(part_2(&lines.collect::<std::io::Result<Vec<String>>>()?)?),
			aoc_utils::test::ExampleInputFilePath::Version(2),
			(6, 4),
		)
		.expect("could not run example for part 2");
	}
}
