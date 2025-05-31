use std::collections::HashMap;
use std::str::FromStr;

#[derive(Debug)]
enum ParseClaimRectangleError {
	IdMissing,
	WrongIdPrefix,
	WrongIdSeparator,
	OffsetMissing,
	WrongOffsetSuffix,
	NotEnoughOffsetComponents,
	SizeMissing,
	NotEnoughSizeComponents,
	ParseInt(std::num::ParseIntError),
}

impl std::fmt::Display for ParseClaimRectangleError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::IdMissing => write!(f, "id is not provided"),
			Self::WrongIdPrefix => write!(f, "id must have the prefix `#`"),
			Self::WrongIdSeparator => write!(f, "id must be followed by the word `@`"),
			Self::OffsetMissing => write!(f, "offset is not provided"),
			Self::WrongOffsetSuffix => write!(f, "offset must end with `:`"),
			Self::NotEnoughOffsetComponents => write!(f, "offset must contain 2 integers"),
			Self::SizeMissing => write!(f, "size is not provided"),
			Self::NotEnoughSizeComponents => write!(f, "size must contain two integers"),
			Self::ParseInt(parse_int_error) => write!(f, "error parsing int: {}", parse_int_error),
		}
	}
}

impl std::error::Error for ParseClaimRectangleError {}

struct ClaimRectangle {
	id: u32,
	offset: (u32, u32),
	size: (u32, u32),
}

impl std::str::FromStr for ClaimRectangle {
	type Err = ParseClaimRectangleError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		// example
		// #1 @ 493,113: 12x14
		let mut words = string.split_whitespace();
		let id = words
			.next()
			.ok_or(Self::Err::IdMissing)?
			.strip_prefix('#')
			.ok_or(Self::Err::WrongIdPrefix)?
			.parse::<u32>()
			.map_err(Self::Err::ParseInt)?;
		if words.next() != Some("@") {
			return Err(Self::Err::WrongIdSeparator);
		}
		let offset_string = words
			.next()
			.ok_or(Self::Err::OffsetMissing)?
			.strip_suffix(':')
			.ok_or(Self::Err::WrongOffsetSuffix)?;
		let offset_components = offset_string
			.split(',')
			.map(|component| component.parse::<u32>())
			.take(2)
			.collect::<Result<Vec<u32>, std::num::ParseIntError>>()
			.map_err(Self::Err::ParseInt)?;
		if offset_components.len() != 2 {
			return Err(Self::Err::NotEnoughOffsetComponents);
		}
		let offset = (offset_components[0], offset_components[1]);
		let size_string = words.next().ok_or(Self::Err::SizeMissing)?;
		let size_components = size_string
			.split('x')
			.map(|component| component.parse::<u32>())
			.take(2)
			.collect::<Result<Vec<u32>, std::num::ParseIntError>>()
			.map_err(Self::Err::ParseInt)?;
		if size_components.len() != 2 {
			return Err(Self::Err::NotEnoughSizeComponents);
		}
		let size = (size_components[0], size_components[1]);
		Ok(Self { id, offset, size })
	}
}

fn claim_rectangle(
	claimed_squares: &mut HashMap<(usize, usize), usize>,
	rectangle: &ClaimRectangle,
) {
	for y in rectangle.offset.1..rectangle.offset.1 + rectangle.size.1 {
		for x in rectangle.offset.0..rectangle.offset.0 + rectangle.size.0 {
			let coordinates = (x as usize, y as usize);
			match claimed_squares.get_mut(&coordinates) {
				Some(count) => *count += 1,
				None => {
					claimed_squares.insert(coordinates, 1);
				}
			}
		}
	}
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;

	let claim_rectangles = lines
		.map(|line| Ok(ClaimRectangle::from_str(&line?)?))
		.collect::<aoc_utils::Result<Vec<ClaimRectangle>>>()?;

	let mut claimed_squares = HashMap::<(usize, usize), usize>::new();
	for rectangle in &claim_rectangles {
		claim_rectangle(&mut claimed_squares, rectangle);
	}
	let overlapping_squares_count = claimed_squares.values().filter(|count| *count > &1).count();
	println!(
		"overlapping squares count: {}",
		aoc_utils::output::highlight(overlapping_squares_count)
	);

	let non_overlapping_rectangle_id = claim_rectangles
		.iter()
		.find(|rectangle| {
			for y in rectangle.offset.1..rectangle.offset.1 + rectangle.size.1 {
				for x in rectangle.offset.0..rectangle.offset.0 + rectangle.size.0 {
					let coordinates = (x as usize, y as usize);
					let overlap_count = claimed_squares.get(&coordinates).unwrap();
					if overlap_count > &1 {
						return false;
					}
				}
			}
			true
		})
		.expect("did not find non overlapping rectangle")
		.id;
	println!(
		"non overlapping rectangle id: {}",
		aoc_utils::output::highlight(non_overlapping_rectangle_id)
	);

	Ok(())
}
