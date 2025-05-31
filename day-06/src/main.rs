use std::collections::HashMap;

fn convex_hull(points: &[(i32, i32)]) -> Vec<(i32, i32)> {
	match points.len() {
		0 => vec![],
		1 => vec![points[0]],
		_ => {
			let mut points = points.to_vec();
			let (pivot_index, pivot) = points
				.iter()
				.enumerate()
				.min_by(|(_, a), (_, b)| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)))
				.unwrap();
			let pivot = *pivot;
			points.remove(pivot_index);

			points.sort_by(|a, b| {
				let angle_a = angle_using_pivot(pivot, *a);
				let angle_b = angle_using_pivot(pivot, *b);
				if angle_a < angle_b {
					std::cmp::Ordering::Less
				} else if angle_a > angle_b {
					std::cmp::Ordering::Greater
				} else {
					a.0.cmp(&b.0)
				}
			});

			let mut stack = vec![pivot, points[0]];
			for current_point in points.into_iter().skip(1) {
				let mut stack_length = stack.len();
				while stack_length >= 2
					&& is_on_the_right(
						current_point,
						stack[stack_length - 2],
						stack[stack_length - 1],
					) {
					stack_length -= 1;
					stack.pop();
				}
				stack.push(current_point);
			}
			stack
		}
	}
}

fn angle_using_pivot(pivot: (i32, i32), point: (i32, i32)) -> f32 {
	if pivot == point {
		std::f32::consts::PI
	} else {
		(point.1 as f32 - pivot.1 as f32).atan2(point.0 as f32 - pivot.0 as f32)
	}
}

fn is_on_the_right(a: (i32, i32), b: (i32, i32), c: (i32, i32)) -> bool {
	cross_product(a, b, c) <= 0
}

fn cross_product(a: (i32, i32), b: (i32, i32), c: (i32, i32)) -> i32 {
	(b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1)
}

fn parse_point(line: &str) -> aoc_utils::Result<(i32, i32)> {
	let components = line
		.split(',')
		.map(|component| component.trim().parse::<i32>())
		.take(2)
		.collect::<Result<Vec<i32>, std::num::ParseIntError>>()?;
	if components.len() < 2 {
		Err("point must have two dimensions".into())
	} else {
		Ok((components[0], components[1]))
	}
}

fn manhattan_distance(a: (i32, i32), b: (i32, i32)) -> i32 {
	let x = if a.0 < b.0 { b.0 - a.0 } else { a.0 - b.0 };
	let y = if a.1 < b.1 { b.1 - a.1 } else { a.1 - b.1 };
	x + y
}

fn find_closest_point(point: (i32, i32), points: &[(i32, i32)]) -> Option<(i32, i32)> {
	let mut points: Vec<_> = points.iter().collect();
	points.sort_by_key(|a| manhattan_distance(**a, point));
	if manhattan_distance(point, *points[0]) < manhattan_distance(point, *points[1]) {
		Some(*points[0])
	} else {
		None
	}
}

fn main() -> aoc_utils::Result {
	const PADDING: i32 = 10;
	let lines = aoc_utils::input::read_lines()?;
	let points = lines
		.map(|line| parse_point(&line?))
		.collect::<aoc_utils::Result<Vec<(i32, i32)>>>()?;
	let outline_points = convex_hull(&points);
	let (min_x, max_x, min_y, max_y) =
		outline_points
			.iter()
			.fold((i32::MAX, i32::MIN, i32::MAX, i32::MIN), |acc, current| {
				(
					std::cmp::min(acc.0, current.0),
					std::cmp::max(acc.1, current.0),
					std::cmp::min(acc.2, current.1),
					std::cmp::max(acc.3, current.1),
				)
			});
	let mut closets_points = HashMap::<(i32, i32), Vec<(i32, i32)>>::new();
	for y in min_y - PADDING..=max_y + PADDING {
		for x in min_x - PADDING..=max_x + PADDING {
			if let Some(closets_point) = find_closest_point((x, y), &points) {
				match closets_points.get_mut(&closets_point) {
					Some(points) => (*points).push((x, y)),
					None => {
						closets_points.insert(closets_point, vec![(x, y)]);
					}
				}
			}
		}
	}
	let closets_points = closets_points
		.into_iter()
		.filter(|(_, area_points)| {
			!area_points.iter().any(|area_point| {
				area_point.0 == min_x - PADDING
					|| area_point.0 == max_x + PADDING
					|| area_point.1 == min_y - PADDING
					|| area_point.1 == max_y + PADDING
			})
		})
		.collect::<Vec<_>>();
	let max_area = closets_points
		.iter()
		.map(|(_, area_points)| area_points.len())
		.max()
		.unwrap();
	println!(
		"the largest area has a size of {}",
		aoc_utils::output::highlight(max_area)
	);

	const MAX_DISTANCE_SUM: i32 = 10_000;
	let mut in_safe_area = 0;
	for y in min_y..=max_y {
		for x in min_x..=max_x {
			let distances: i32 = points
				.iter()
				.map(|current_point| manhattan_distance(*current_point, (x, y)))
				.sum();
			if distances < MAX_DISTANCE_SUM {
				in_safe_area += 1;
			}
		}
	}
	println!(
		"in safe area: {}",
		aoc_utils::output::highlight(in_safe_area)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::convex_hull;

	#[test]
	fn convex_hull_returns_empty_vec_for_empty_argument() {
		assert_eq!(convex_hull(&[]), vec![]);
	}

	#[test]
	fn convex_hull_returns_single_element_vec_for_single_point() {
		assert_eq!(convex_hull(&[(32, 12)]), vec![(32, 12)]);
		assert_eq!(convex_hull(&[(0, 11)]), vec![(0, 11)]);
	}
}
