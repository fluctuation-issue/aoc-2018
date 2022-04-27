use std::collections::{BinaryHeap, HashMap};

pub struct ClayVeinScan {
	x_range: std::ops::Range<u32>,
	y_range: std::ops::Range<u32>,
}

impl std::fmt::Display for ClayVeinScan {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(
			f,
			"clay vein scan: x range {:?} and y range {:?}",
			self.x_range, self.y_range
		)
	}
}

fn try_to_parse_range(input: &str) -> Result<std::ops::Range<u32>, &'static str> {
	let mut bounds = input
		.split("..")
		.filter_map(|component| {
			let component = component.trim();
			if component.is_empty() {
				None
			} else {
				Some(component)
			}
		})
		.take(2);
	let lower_string = bounds.next().ok_or("lower bound not provided")?;
	let lower = lower_string
		.parse::<u32>()
		.map_err(|_| "lower bound must be a positive integer")?;
	let upper_string = bounds.next().ok_or("upper bound not provided")?;
	let upper = upper_string
		.parse::<u32>()
		.map_err(|_| "upper bound must be a positive integer")?;
	if lower > upper {
		Err("lower bound must be lower than upper bound")
	} else {
		let range = lower..upper + 1;
		Ok(range)
	}
}

fn try_to_parse_range_or_single_value_range(
	input: &str,
) -> Result<std::ops::Range<u32>, &'static str> {
	if input.contains("..") {
		try_to_parse_range(input)
	} else {
		let value = input.parse::<u32>().map_err(|_| "must be an integer")?;
		Ok(value..value + 1)
	}
}

impl std::str::FromStr for ClayVeinScan {
	type Err = &'static str;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		let components = string
			.split(',')
			.filter_map(|component| {
				let component = component.trim();
				if component.is_empty() {
					None
				} else if let Some(x) = component.strip_prefix("x=") {
					Some(('x', x))
				} else {
					component.strip_prefix("y=").map(|y| ('y', y))
				}
			})
			.take(2)
			.collect::<HashMap<char, &str>>();
		let x_string = components.get(&'x').ok_or("x missing")?;
		let x_range = try_to_parse_range_or_single_value_range(x_string)?;
		let y_string = components.get(&'y').ok_or("y missing")?;
		let y_range = try_to_parse_range_or_single_value_range(y_string)?;
		Ok(Self { x_range, y_range })
	}
}

#[derive(Copy, Clone)]
pub enum Case {
	Clay,
	Sand,
	FlowingWater,
	RestingWater,
	Spring,
}

struct Bounds {
	min_x: u32,
	max_x: u32,
	min_y: u32,
	max_y: u32,
}

impl Bounds {
	fn width(&self) -> u32 {
		self.max_x + 1 - self.min_x
	}

	fn height(&self) -> u32 {
		self.max_y + 1 - self.min_y
	}
}

impl std::fmt::Display for Bounds {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(
			f,
			"x: {} / y: {}, with: {} / height {}",
			self.min_x,
			self.min_y,
			self.width(),
			self.height()
		)
	}
}

fn get_scans_bounds(scans: &[ClayVeinScan]) -> Bounds {
	scans.iter().fold(
		Bounds {
			min_x: u32::MAX,
			max_x: u32::MIN,
			min_y: u32::MAX,
			max_y: u32::MIN,
		},
		|acc, current| Bounds {
			min_x: std::cmp::min(acc.min_x, current.x_range.start),
			max_x: std::cmp::max(acc.max_x, current.x_range.end),
			min_y: std::cmp::min(acc.min_y, current.y_range.start),
			max_y: std::cmp::max(acc.max_y, current.y_range.end),
		},
	)
}

#[derive(Clone)]
pub struct Grid {
	cases: Vec<Case>,
	width: usize,
	height: usize,
}

impl Grid {
	pub fn from_scans(scans: &[ClayVeinScan]) -> Self {
		let bounds = get_scans_bounds(scans);
		let (width, height) = (bounds.width() as usize + 1, bounds.max_y as usize);
		let mut cases = vec![Case::Sand; width * height];
		for scan in scans {
			for y_scan in scan.y_range.clone() {
				let y = y_scan;
				for x_scan in scan.x_range.clone() {
					let x = x_scan - bounds.min_x + 1;
					cases[x as usize + y as usize * width] = Case::Clay;
				}
			}
		}
		cases[(500 - bounds.min_x + 1) as usize] = Case::Spring;
		Self {
			cases,
			width,
			height
		}
	}

	pub fn width(&self) -> usize {
		self.width
	}

	pub fn height(&self) -> usize {
		self.height
	}

	pub fn get_cases(&self) -> &Vec<Case> {
		&self.cases
	}

	pub fn flood(&mut self) {
		let mut heap = BinaryHeap::new();
		let spring_index = self
			.cases
			.iter()
			.position(|case| matches!(case, Case::Spring))
			.expect("did not find spring");
		let spring_position = (spring_index % self.width, spring_index / self.width + 1);
		heap.push(Flow {
			direction: FlowDirection::Down,
			start: spring_position,
		});

		while let Some(flow) = heap.pop() {
			let new_flows = self.perform_flow(flow);
			for new_flow in new_flows {
				heap.push(new_flow);
			}
		}
	}

	fn perform_flow(&mut self, flow: Flow) -> Vec<Flow> {
		let (x, mut y) = flow.start;
		match flow.direction {
			FlowDirection::Down => {
				while y < self.height && matches!(self.get_case(x, y), Case::Sand) {
					self.set_case(x, y, Case::FlowingWater);
					y += 1;
				}
				let reached_end_of_grid = y + 1 > self.height;
				if reached_end_of_grid {
					vec![]
				} else {
					vec![Flow {
						direction: FlowDirection::Horizontal,
						start: (x, y - 1),
					}]
				}
			}
			FlowDirection::Horizontal => {
				if matches!(self.get_case(x, y), Case::RestingWater) {
					return vec![];
				}
				let mut left_x = x;
				while matches!(
					self.get_case(left_x, y + 1),
					Case::Clay | Case::RestingWater
				) && left_x > 0
					&& !matches!(self.get_case(left_x - 1, y), Case::Clay)
				{
					left_x -= 1;
				}
				let mut right_x = x;
				while matches!(
					self.get_case(right_x, y + 1),
					Case::Clay | Case::RestingWater
				) && right_x + 1 < self.width
					&& !matches!(self.get_case(right_x + 1, y), Case::Clay)
				{
					right_x += 1;
				}

				let can_flow_under_left =
					y + 1 < self.height && matches!(self.get_case(left_x, y + 1), Case::Sand);
				let can_flow_under_right =
					y + 1 < self.height && matches!(self.get_case(right_x, y + 1), Case::Sand);
				let is_blocked_by_clay_right =
					right_x + 1 < self.width && matches!(self.get_case(right_x + 1, y), Case::Clay);
				let is_blocked_by_clay_left =
					left_x > 0 && matches!(self.get_case(left_x - 1, y), Case::Clay);
				let is_resting_water = is_blocked_by_clay_left && is_blocked_by_clay_right;

				let water_case = if is_resting_water {
					Case::RestingWater
				} else {
					Case::FlowingWater
				};
				for horizontal_x in left_x..=right_x {
					self.set_case(horizontal_x, y, water_case);
				}
				if is_resting_water {
					if y > 1 {
						vec![Flow {
							start: (x, y - 1),
							direction: FlowDirection::Horizontal,
						}]
					} else {
						vec![]
					}
				} else {
					let mut result = Vec::new();
					if can_flow_under_left {
						result.push(Flow {
							start: (left_x, y + 1),
							direction: FlowDirection::Down,
						});
					}
					if can_flow_under_right {
						result.push(Flow {
							start: (right_x, y + 1),
							direction: FlowDirection::Down,
						});
					}
					result
				}
			}
		}
	}

	#[inline]
	fn set_case(&mut self, x: usize, y: usize, case: Case) {
		self.cases[x + y * self.width] = case;
	}

	#[inline]
	pub fn get_case(&self, x: usize, y: usize) -> &Case {
		&self.cases[x + y * self.width]
	}
}

impl std::fmt::Display for Grid {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		for y in 0..self.height {
			for x in 0..self.width {
				write!(
					f,
					"{}",
					match self.cases[x + y * self.width] {
						Case::Clay => '#',
						Case::Sand => '.',
						Case::FlowingWater => '|',
						Case::RestingWater => '~',
						Case::Spring => '+',
					}
				)?;
			}
			writeln!(f)?;
		}
		Ok(())
	}
}

#[derive(Eq, PartialEq, Debug)]
struct Flow {
	direction: FlowDirection,
	start: (usize, usize),
}

impl std::cmp::Ord for Flow {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		self.start
			.1
			.cmp(&other.start.1)
			.then_with(|| self.start.0.cmp(&other.start.0))
			.then_with(|| self.direction.cmp(&other.direction))
	}
}

impl std::cmp::PartialOrd for Flow {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

#[derive(Eq, PartialEq, Ord, PartialOrd, Debug)]
enum FlowDirection {
	Down,
	Horizontal,
}
