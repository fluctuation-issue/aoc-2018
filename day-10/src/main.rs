use std::str::FromStr;

#[derive(Debug, Eq, PartialEq, Clone)]
struct Point {
	position: (i32, i32),
	velocity: (i32, i32),
}

#[derive(Debug, Eq, PartialEq)]
enum ParsePointError {
	PositionMissing,
	VelocityMissing,
	CoordinateMissingX,
	CoordinateMissingY,
	ParseInt(std::num::ParseIntError),
}

impl std::fmt::Display for ParsePointError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::PositionMissing => write!(f, "position is missing"),
			Self::VelocityMissing => write!(f, "velocity is missing"),
			Self::CoordinateMissingX => write!(f, "x component is missing for coordinate"),
			Self::CoordinateMissingY => write!(f, "y component is missing for coordinate"),
			Self::ParseInt(parse_int_error) => write!(f, "parse int error: {}", parse_int_error),
		}
	}
}

impl std::error::Error for ParsePointError {}

impl std::str::FromStr for Point {
	type Err = ParsePointError;
	// position=<-31684, -53051> velocity=< 3,  5>
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		let position_index = string.find("position").ok_or(Self::Err::PositionMissing)?;
		let position_start_index = string[position_index..]
			.find('<')
			.ok_or(Self::Err::PositionMissing)?
			+ position_index;
		let position_end_index = string[position_index..]
			.find('>')
			.ok_or(Self::Err::PositionMissing)?
			+ position_index;
		let position = parse_coordinates(&string[position_start_index + 1..position_end_index])?;
		let velocity_index = string.find("velocity").ok_or(Self::Err::VelocityMissing)?;
		let velocity_start_index = string[velocity_index..]
			.find('<')
			.ok_or(Self::Err::VelocityMissing)?
			+ velocity_index;
		let velocity_end_index = string[velocity_index..]
			.find('>')
			.ok_or(Self::Err::VelocityMissing)?
			+ velocity_index;
		let velocity = parse_coordinates(&string[velocity_start_index + 1..velocity_end_index])?;

		Ok(Self { position, velocity })
	}
}

fn parse_coordinates(string: &str) -> Result<(i32, i32), ParsePointError> {
	let mut components = string
		.split(',')
		.filter_map(|line| {
			let line = line.trim();
			if line.is_empty() {
				None
			} else {
				Some(line)
			}
		})
		.take(2);
	let x = components
		.next()
		.ok_or(ParsePointError::CoordinateMissingX)?
		.parse::<i32>()
		.map_err(ParsePointError::ParseInt)?;
	let y = components
		.next()
		.ok_or(ParsePointError::CoordinateMissingY)?
		.parse::<i32>()
		.map_err(ParsePointError::ParseInt)?;
	Ok((x, y))
}

fn tga_with_pixels(width: usize, height: usize, pixels: &[u8]) -> Vec<u8> {
	assert_eq!(width * height * 3, pixels.len());
	let mut tga = vec![0; 18 + width * height * 3];
	tga[2] = 2;
	tga[12] = (255 & width) as u8;
	tga[13] = (255 & (width >> 8)) as u8;
	tga[14] = (255 & height) as u8;
	tga[15] = (255 & (height >> 8)) as u8;
	tga[16] = 24;
	tga[17] = 32;
	for y in 0..height {
		for x in 0..width {
			let pixel_index = y * width + x;
			let (r, g, b) = (
				pixels[pixel_index * 3],
				pixels[pixel_index * 3 + 1],
				pixels[pixel_index * 3 + 2],
			);
			tga[pixel_index * 3 + 18] = b;
			tga[pixel_index * 3 + 19] = g;
			tga[pixel_index * 3 + 20] = r;
		}
	}
	tga
}

fn get_points_bounds(points: &[Point]) -> (i32, i32, i32, i32) {
	points
		.iter()
		.fold((i32::MAX, i32::MIN, i32::MAX, i32::MIN), |acc, current| {
			(
				std::cmp::min(current.position.0, acc.0),
				std::cmp::max(current.position.0, acc.1),
				std::cmp::min(current.position.1, acc.2),
				std::cmp::max(current.position.1, acc.3),
			)
		})
}

fn get_size(bounds: (i32, i32, i32, i32)) -> (usize, usize) {
	let (min_x, max_x, min_y, max_y) = bounds;
	let width = (max_x - min_x + 1) as usize;
	let height = (max_y - min_y + 1) as usize;
	(width, height)
}

fn make_tga_image(points: &[Point]) -> (usize, usize, Vec<u8>) {
	let bounds = get_points_bounds(points);
	let (min_x, _, min_y, _) = bounds;
	let (width, height) = get_size(bounds);
	let mut pixels = vec![255; width * height * 3];
	for point in points {
		let x = (point.position.0 - min_x) as usize;
		let y = (point.position.1 - min_y) as usize;
		let pixel_index = (x + y * width) * 3;
		pixels[pixel_index] = 255;
		pixels[pixel_index + 1] = 0;
		pixels[pixel_index + 2] = 0;
	}
	(width, height, pixels)
}

fn tick_points(points: &mut [Point]) {
	for point in points {
		point.position.0 += point.velocity.0;
		point.position.1 += point.velocity.1;
	}
}

fn part_1(points: &[Point]) {
	use std::io::Write;

	let mut points: Vec<Point> = points.iter().map(Clone::clone).collect();
	let mut previous_width = usize::MAX;
	let mut increase_counter = 0;
	let mut step = 0;

	eprintln!();
	while increase_counter < 10 && step < 500_000 {
		step += 1;

		let bounds = get_points_bounds(&points);
		let size = get_size(bounds);
		let did_increase = size.0 > previous_width;
		if did_increase {
			increase_counter += 1;
		}
		previous_width = size.0;

		eprintln!("\x1b[1K[\x1b[1Astep: {} / w: {} / h: {}", step, size.0, size.1);
		tick_points(&mut points);
		if size.0 > 2048 || size.1 > 256 {
			continue;
		}

		let (width, height, pixels) = make_tga_image(&points);
		let tga_bytes = tga_with_pixels(width, height, &pixels);
		let mut out = std::fs::File::create(format!("step_{}.tga", step)).unwrap();
		out.write_all(&tga_bytes).unwrap();
	}
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let points = lines
		.map(|line| Ok(Point::from_str(&line?)?))
		.collect::<aoc_utils::Result<Vec<Point>>>()?;

	part_1(&points);
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{ParsePointError, Point};
	use std::str::FromStr;

	#[test]
	fn parse_point_position_missing() {
		assert_eq!(Point::from_str(""), Err(ParsePointError::PositionMissing));
		assert_eq!(
			Point::from_str("position"),
			Err(ParsePointError::PositionMissing)
		);
		assert_eq!(
			Point::from_str("position<"),
			Err(ParsePointError::PositionMissing)
		);
		assert_eq!(
			Point::from_str("position>"),
			Err(ParsePointError::PositionMissing)
		);
	}

	#[test]
	fn parse_point_velocity_missing() {
		assert_eq!(
			Point::from_str("position<0,0>"),
			Err(ParsePointError::VelocityMissing)
		);
		assert_eq!(
			Point::from_str("position<0,0> velocity"),
			Err(ParsePointError::VelocityMissing)
		);
		assert_eq!(
			Point::from_str("position<0,0> velocity<"),
			Err(ParsePointError::VelocityMissing)
		);
		assert_eq!(
			Point::from_str("position<0,0> velocity>"),
			Err(ParsePointError::VelocityMissing)
		);
	}

	#[test]
	fn parse_point_coordinate_missing_x() {
		assert_eq!(
			Point::from_str("position<>"),
			Err(ParsePointError::CoordinateMissingX)
		);
		assert_eq!(
			Point::from_str("position<0,1> velocity<>"),
			Err(ParsePointError::CoordinateMissingX)
		);
		assert_eq!(
			Point::from_str("position<> velocity<0,1>"),
			Err(ParsePointError::CoordinateMissingX)
		);
	}

	#[test]
	fn parse_point_coordinate_missing_y() {
		assert_eq!(
			Point::from_str("position<10>"),
			Err(ParsePointError::CoordinateMissingY)
		);
		assert_eq!(
			Point::from_str("position<0,1> velocity<21>"),
			Err(ParsePointError::CoordinateMissingY)
		);
	}

	#[test]
	fn parse_point_parse_int_error() {
		assert!(Point::from_str("position<1a0, 1>").is_err());
	}

	#[test]
	fn can_parse_point() {
		assert_eq!(
			Point::from_str("position<1,2> velocity<3,4>"),
			Ok(Point {
				position: (1, 2),
				velocity: (3, 4)
			})
		);
		assert_eq!(
			Point::from_str("position=<1,2> velocity=<3,4>"),
			Ok(Point {
				position: (1, 2),
				velocity: (3, 4)
			})
		);
		assert_eq!(
			Point::from_str("velocity=<3,4>position=<,1,2> "),
			Ok(Point {
				position: (1, 2),
				velocity: (3, 4)
			})
		);
		assert_eq!(
			Point::from_str("velocity=<3,4>position=<,103,,2> "),
			Ok(Point {
				position: (103, 2),
				velocity: (3, 4)
			})
		);
	}
}
