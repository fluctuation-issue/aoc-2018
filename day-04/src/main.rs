use std::collections::HashMap;
use std::str::FromStr;

#[derive(Debug)]
enum ParseDateError {
	YearMissing,
	MonthMissing,
	DayMissing,
	HourMissing,
	MinuteMissing,
	ParseInt(std::num::ParseIntError),
}

impl std::fmt::Display for ParseDateError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::YearMissing => write!(f, "year is not provided"),
			Self::MonthMissing => write!(f, "month is not provided"),
			Self::DayMissing => write!(f, "day is not provided"),
			Self::HourMissing => write!(f, "hour is not provided"),
			Self::MinuteMissing => write!(f, "minute is not provided"),
			Self::ParseInt(parse_int_error) => write!(f, "parse int error: {}", parse_int_error),
		}
	}
}

impl std::error::Error for ParseDateError {}

#[derive(Eq, PartialEq, Copy, Clone, Debug)]
struct Date {
	year: u32,
	month: u8,
	day: u8,
	hour: u8,
	minute: u8,
}

impl std::fmt::Display for Date {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(
			f,
			"{}/{:02}/{:02} {:02}:{:02}",
			self.year, self.month, self.day, self.hour, self.minute
		)
	}
}

impl std::cmp::Ord for Date {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		self.year
			.cmp(&other.year)
			.then_with(|| self.month.cmp(&other.month))
			.then_with(|| self.day.cmp(&other.day))
			.then_with(|| self.hour.cmp(&other.hour))
			.then_with(|| self.minute.cmp(&other.minute))
	}
}

impl std::cmp::PartialOrd for Date {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

impl std::str::FromStr for Date {
	type Err = ParseDateError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		let mut components = string.split_whitespace();

		let date_string = components.next().expect("date was not provided");
		let mut date_components = date_string.split('-');
		let year = date_components
			.next()
			.ok_or(Self::Err::YearMissing)?
			.parse::<u32>()
			.map_err(Self::Err::ParseInt)?;
		let month = date_components
			.next()
			.ok_or(Self::Err::MonthMissing)?
			.trim_start_matches('0')
			.parse::<u8>()
			.map_err(Self::Err::ParseInt)?;
		let day = date_components
			.next()
			.ok_or(Self::Err::DayMissing)?
			.trim_start_matches('0')
			.parse::<u8>()
			.map_err(Self::Err::ParseInt)?;

		let time_string = components.next().expect("time was not provided");
		let mut time_components = time_string.split(':');
		let hour_string = time_components
			.next()
			.ok_or(Self::Err::HourMissing)?
			.trim_start_matches('0');
		let hour = if hour_string.is_empty() {
			0
		} else {
			hour_string.parse::<u8>().map_err(Self::Err::ParseInt)?
		};
		let minute_string = time_components
			.next()
			.ok_or(Self::Err::MinuteMissing)?
			.trim_start_matches('0');
		let minute = if minute_string.is_empty() {
			0
		} else {
			minute_string.parse::<u8>().map_err(Self::Err::ParseInt)?
		};

		Ok(Self {
			year,
			month,
			day,
			hour,
			minute,
		})
	}
}

#[derive(Debug)]
enum ParseGuardObservationKindError {
	StartsShiftInvalid,
	UnknownCommand,
	ParseInt(std::num::ParseIntError),
}

impl std::fmt::Display for ParseGuardObservationKindError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::StartsShiftInvalid => write!(f, "starts shift observation is not valid"),
			Self::UnknownCommand => write!(f, "observation kind is not known"),
			Self::ParseInt(parse_int_error) => write!(f, "parse int error: {}", parse_int_error),
		}
	}
}

impl std::error::Error for ParseGuardObservationKindError {}

#[derive(Debug)]
enum GuardObservationKind {
	StartsShift(u32),
	FallsAsleep,
	WakesUp,
}

impl std::str::FromStr for GuardObservationKind {
	type Err = ParseGuardObservationKindError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		if let Some(starts_shift_string) = string.strip_prefix("Guard #") {
			let id = starts_shift_string
				.strip_suffix("begins shift")
				.ok_or(Self::Err::StartsShiftInvalid)?
				.trim()
				.parse::<u32>()
				.map_err(Self::Err::ParseInt)?;
			Ok(Self::StartsShift(id))
		} else if string == "falls asleep" {
			Ok(Self::FallsAsleep)
		} else if string == "wakes up" {
			Ok(Self::WakesUp)
		} else {
			Err(Self::Err::UnknownCommand)
		}
	}
}

#[derive(Debug)]
enum ParseGuardObservationError {
	DateInvalidSuffix,
	DateInvalidPrefix,
	ParseDate(ParseDateError),
	ParseKind(ParseGuardObservationKindError),
}

impl std::fmt::Display for ParseGuardObservationError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::DateInvalidSuffix => write!(f, "date must end with `]`"),
			Self::DateInvalidPrefix => write!(f, "date must start with `[`"),
			Self::ParseDate(parse_date_error) => {
				write!(f, "error parsing date: {}", parse_date_error)
			}
			Self::ParseKind(parse_guard_observation_kind_error) => write!(
				f,
				"error parsing observation kind: {}",
				parse_guard_observation_kind_error
			),
		}
	}
}

impl std::error::Error for ParseGuardObservationError {}

#[derive(Debug)]
struct GuardObservation {
	date: Date,
	kind: GuardObservationKind,
}

impl std::str::FromStr for GuardObservation {
	type Err = ParseGuardObservationError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		let date_end_index = string.find(']').ok_or(Self::Err::DateInvalidSuffix)?;
		let date_string = &string[..date_end_index]
			.strip_prefix('[')
			.ok_or(Self::Err::DateInvalidPrefix)?;
		let date = Date::from_str(date_string).map_err(Self::Err::ParseDate)?;

		let kind = GuardObservationKind::from_str(string[date_end_index + 1..].trim())
			.map_err(Self::Err::ParseKind)?;

		Ok(Self { date, kind })
	}
}

fn parse_observations(lines: aoc_utils::input::Lines) -> aoc_utils::Result<Vec<GuardObservation>> {
	let mut observations = lines
		.map(|line| Ok(GuardObservation::from_str(&line?)?))
		.collect::<aoc_utils::Result<Vec<_>>>()?;
	observations.sort_by_key(|observation| observation.date);
	Ok(observations)
}

fn get_time_asleep(sleeping_ranges: &[std::ops::Range<u8>]) -> usize {
	sleeping_ranges.iter().map(|range| range.len()).sum()
}

fn find_best_minute(sleeping_ranges: &[std::ops::Range<u8>]) -> u8 {
	let mut best_minute = 0;
	let mut max_ranges = 0;
	for minute in 0..=59 {
		let current_ranges_count = sleeping_ranges
			.iter()
			.filter(|range| range.contains(&minute))
			.count();
		if current_ranges_count > max_ranges {
			max_ranges = current_ranges_count;
			best_minute = minute;
		}
	}
	best_minute
}

fn get_most_sleeping_frequency(sleeping_ranges: &[std::ops::Range<u8>]) -> usize {
	(0..=59)
		.map(|minute| {
			sleeping_ranges
				.iter()
				.filter(|range| range.contains(&minute))
				.count()
		})
		.max()
		.unwrap()
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let observations = parse_observations(lines)?;

	let mut asleep = HashMap::<u32, Vec<std::ops::Range<u8>>>::new();
	let mut current_guard_id = Option::None;
	let mut start_asleep_minute = 0;
	for observation in observations {
		match observation.kind {
			GuardObservationKind::StartsShift(guard_id) => current_guard_id = Some(guard_id),
			GuardObservationKind::FallsAsleep => start_asleep_minute = observation.date.minute,
			GuardObservationKind::WakesUp => match asleep.get_mut(&current_guard_id.unwrap()) {
				Some(ranges) => (*ranges).push(start_asleep_minute..observation.date.minute),
				None => {
					let new_range = start_asleep_minute..observation.date.minute;
					let ranges_to_insert = vec![new_range];
					asleep.insert(current_guard_id.unwrap(), ranges_to_insert);
				}
			},
		}
	}

	let guard_that_sleeps_the_most = asleep
		.iter()
		.max_by_key(|(_, asleep_ranges)| get_time_asleep(asleep_ranges))
		.expect("could not find ideal guard");
	let asleep_time = get_time_asleep(guard_that_sleeps_the_most.1);
	let best_minute = find_best_minute(guard_that_sleeps_the_most.1);
	eprintln!(
		"guard that sleeps the most: #{}",
		guard_that_sleeps_the_most.0
	);
	eprintln!("asleep time: {}", asleep_time);
	eprintln!("best minute: {}", best_minute);
	println!(
		"analysed value: {}",
		aoc_utils::output::highlight(guard_that_sleeps_the_most.0 * best_minute as u32)
	);

	eprintln!();
	let guard_that_sleeps_the_most_frequently = asleep
		.iter()
		.max_by_key(|(_, asleep_ranges)| get_most_sleeping_frequency(asleep_ranges))
		.expect("could not find ideal guard");
	let asleep_time = get_time_asleep(guard_that_sleeps_the_most_frequently.1);
	let best_minute = find_best_minute(guard_that_sleeps_the_most_frequently.1);
	eprintln!(
		"guard that sleeps the most: #{}",
		guard_that_sleeps_the_most_frequently.0
	);
	eprintln!("asleep time: {}", asleep_time);
	eprintln!("best minute: {}", best_minute);
	println!(
		"analysed value: {}",
		aoc_utils::output::highlight(guard_that_sleeps_the_most_frequently.0 * best_minute as u32)
	);

	Ok(())
}
