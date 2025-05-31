#[derive(Debug, Eq, PartialEq)]
enum NodeError {
	MetadataLengthMissing,
	ChildrenCountMissing,
	NotEnoughData,
}

impl std::fmt::Display for NodeError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::MetadataLengthMissing => write!(f, "metadata length is missing"),
			Self::ChildrenCountMissing => write!(f, "children count is missing"),
			Self::NotEnoughData => write!(f, "not enough data"),
		}
	}
}

impl std::error::Error for NodeError {}

#[derive(Debug, Eq, PartialEq)]
struct Node {
	metadata: Vec<u32>,
	children: Vec<Self>,
}

impl Node {
	fn get_metadata_sum(&self) -> u32 {
		self.metadata.iter().sum::<u32>()
			+ self
				.children
				.iter()
				.fold(0, |acc, current| acc + current.get_metadata_sum())
	}

	fn get_value(&self) -> u32 {
		if self.children.is_empty() {
			self.metadata.iter().sum()
		} else {
			self.metadata.iter().fold(0, |acc, current| {
				if current < &1 {
					acc
				} else {
					let child_index = (current - 1) as usize;
					if child_index + 1 > self.children.len() {
						acc
					} else {
						acc + self.children[child_index].get_value()
					}
				}
			})
		}
	}
}

impl std::convert::TryFrom<&[u32]> for Node {
	type Error = NodeError;
	fn try_from(entries: &[u32]) -> Result<Self, Self::Error> {
		let mut entries = entries.iter();
		parse_node(&mut entries)
	}
}

fn parse_node<'a, I: std::iter::Iterator<Item = &'a u32>>(
	entries: &mut I,
) -> Result<Node, NodeError> {
	let children_count = entries.next().ok_or(NodeError::ChildrenCountMissing)?;
	let metadata_length = entries.next().ok_or(NodeError::MetadataLengthMissing)?;
	let mut children = Vec::new();
	for _ in 0..*children_count {
		children.push(parse_node(entries)?)
	}
	let metadata = entries
		.take(*metadata_length as usize)
		.copied()
		.collect::<Vec<u32>>();
	if metadata.len() < *metadata_length as usize {
		Err(NodeError::NotEnoughData)
	} else {
		Ok(Node { metadata, children })
	}
}

fn main() -> aoc_utils::Result {
	let entries = aoc_utils::input::read_lines()?
		.next()
		.ok_or("could not read first line")??
		.split_whitespace()
		.map(|word| word.parse::<u32>())
		.collect::<Result<Vec<u32>, std::num::ParseIntError>>()?;
	let parent_node = Node::try_from(entries.as_slice())?;
	let metadata_sum = parent_node.get_metadata_sum();
	println!(
		"the metadata sum of the root node is: {}",
		aoc_utils::output::highlight(metadata_sum)
	);

	let value = parent_node.get_value();
	println!(
		"the metadata value of the root node is: {}",
		aoc_utils::output::highlight(value)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{Node, NodeError};

	#[test]
	fn node_requires_children_count() {
		assert_eq!(
			Node::try_from([].as_slice()),
			Err(NodeError::ChildrenCountMissing)
		);
	}

	#[test]
	fn node_requires_metadata_length() {
		assert_eq!(
			Node::try_from([0].as_slice()),
			Err(NodeError::MetadataLengthMissing)
		);
	}

	#[test]
	fn node_no_metadata_no_children() {
		assert_eq!(
			Node::try_from([0, 0].as_slice()),
			Ok(Node {
				metadata: vec![],
				children: vec![]
			})
		);
	}

	#[test]
	fn node_not_enough_data_for_metadata() {
		assert_eq!(
			Node::try_from([0, 1].as_slice()),
			Err(NodeError::NotEnoughData)
		);
	}

	#[test]
	fn node_children_count_missing_for_first_child() {
		assert_eq!(
			Node::try_from([1, 0].as_slice()),
			Err(NodeError::ChildrenCountMissing)
		);
	}

	#[test]
	fn node_not_enought_data_for_child_metadata() {
		assert_eq!(
			Node::try_from([1, 0, 0, 1].as_slice()),
			Err(NodeError::NotEnoughData)
		);
	}

	#[test]
	fn node_no_children() {
		assert_eq!(
			Node::try_from([0, 3, 3, 2, 1].as_slice()),
			Ok(Node {
				metadata: vec![3, 2, 1],
				children: vec![]
			})
		);
	}

	#[test]
	fn node_metadata_and_children() {
		assert_eq!(
			Node::try_from([2, 0, 1, 1, 0, 0, 6, 0, 3, 9, 8, 9].as_slice()),
			Ok(Node {
				metadata: vec![],
				children: vec![
					Node {
						metadata: vec![6],
						children: vec![Node {
							metadata: vec![],
							children: vec![]
						}]
					},
					Node {
						metadata: vec![9, 8, 9],
						children: vec![]
					}
				]
			})
		);
	}

	#[test]
	fn test_metadata_sum() {
		let node = Node::try_from([2, 3, 0, 3, 10, 11, 12, 1, 1, 0, 1, 99, 2, 1, 1, 2].as_slice())
			.unwrap();
		assert_eq!(node.get_metadata_sum(), 138);
	}

	#[test]
	fn test_get_value() {
		let node = Node::try_from([2, 3, 0, 3, 10, 11, 12, 1, 1, 0, 1, 99, 2, 1, 1, 2].as_slice())
			.unwrap();
		assert_eq!(node.get_value(), 66);
	}
}
