use std::str::FromStr;

use day_19::{Device, Instruction, Program};

fn main() -> aoc_utils::Result {
	let mut lines = aoc_utils::input::read_lines()?;
	let instruction_pointer = lines
		.next()
		.ok_or("could not get first line")??
		.strip_prefix("#ip")
		.ok_or("invalid instruction pointer: must start with `#ip`")?
		.trim()
		.parse::<usize>()
		.map_err(|_| "instruction pointer must be an integer")?;
	let instructions = lines
		.map(|line| Ok(Instruction::from_str(&line?)?))
		.collect::<aoc_utils::Result<Vec<Instruction>>>()?;

	part_1(instruction_pointer, &instructions);
	part_2(instruction_pointer, &instructions);

	Ok(())
}

fn part_1(instruction_pointer: usize, instructions: &[Instruction]) {
	let program = Program::new(instructions);
	let mut device = Device::new(instruction_pointer, program);
	device.run();
	let registers = device.get_registers();
	println!(
		"after executing the program, register \x1b[32m0\x1b[0m is left with value: {}",
		aoc_utils::output::highlight(registers[0])
	);
}

fn part_2(instruction_pointer: usize, instructions: &[Instruction]) {
	let limit = part_2_get_limit(instruction_pointer, instructions);

	eprintln!(
		"About to compute factors sum for limit: {}",
		aoc_utils::output::highlight_soft(limit)
	);

	let factors_sum = part_2_compute_factors_sum(limit);
	println!(
		"the factors sum is: {}",
		aoc_utils::output::highlight(factors_sum)
	);
}

fn part_2_get_limit(instruction_pointer: usize, instructions: &[Instruction]) -> u32 {
	let program = Program::new(instructions);
	let mut device = Device::new(instruction_pointer, program);
	device.set_register(0, 1);
	while device.get_registers()[0] > 0 {
		device.step();
	}
	device.get_registers()[3] as u32
}

fn part_2_compute_factors_sum(limit: u32) -> u32 {
	use std::collections::HashSet;

	let limit_factors = factors(limit);
	let factors_count = limit_factors.len();
	let mut unique_dividers = HashSet::new();
	for factors_include_index in 0..1 << factors_count {
		let include_factors = (0..factors_count)
			.map(|i| ((factors_include_index >> i) & 1) == 1)
			.collect::<Vec<bool>>();
		let included_factors =
			limit_factors
				.iter()
				.copied()
				.enumerate()
				.filter_map(|(factor_index, factor)| {
					if include_factors[factor_index] {
						Some(factor)
					} else {
						None
					}
				});

		let new_value = included_factors.product();
		unique_dividers.insert(new_value);
	}
	unique_dividers.iter().sum()
}

fn factors(n: u32) -> Vec<u32> {
	fn helper(n: u32) -> Vec<u32> {
		if is_prime(n) {
			vec![1, n]
		} else {
			for i in 2..=n {
				if n % i == 0 {
					return std::iter::once(i)
						.chain(factors(n / i).into_iter())
						.collect();
				}
			}
			panic!("first component is not found");
		}
	}

	let mut components = helper(n);
	components.sort_unstable();
	components
}

fn is_prime(n: u32) -> bool {
	if n % 2 == 0 {
		false
	} else if n < 4 {
		true
	} else {
		let limit = (n as f32).sqrt().ceil() as u32;

		let mut i = 3;
		while i + 1 < limit {
			if n % i == 0 {
				return false;
			}
			i += 2;
		}
		true
	}
}
