use std::str::FromStr;

use day_20::{find_furthest_room, find_rooms_shortest_distance, Base, BranchedPath};

fn main() -> aoc_utils::Result {
	let input = aoc_utils::input::read_lines()?
		.next()
		.ok_or("could not read input first line")??;
	assert!(input.starts_with('^'));
	assert!(input.ends_with('$'));

	let path = BranchedPath::from_str(&input[1..input.len() - 1])?;
	let base = Base::from_branched_path(path);

	let distances = find_rooms_shortest_distance(&base);
	let furthest_room = find_furthest_room(&distances);
	println!(
		"furthest room at {} has distance of {}",
		aoc_utils::output::highlight_soft(format!("({}, {})", furthest_room.x, furthest_room.y,)),
		aoc_utils::output::highlight(furthest_room.distance)
	);

	let accessible_with_thousand_doors = distances
		.iter()
		.filter(|distance| distance.distance >= 1000)
		.count();
	println!(
		"rooms accessible with thousand doors at least: {}",
		aoc_utils::output::highlight(accessible_with_thousand_doors)
	);

	Ok(())
}
