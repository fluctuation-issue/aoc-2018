use std::collections::{HashMap, HashSet};

const INSTRUCTION_OPERATIONS: [InstructionOperation; 16] = [
	InstructionOperation::AddRegister,
	InstructionOperation::AddImmediate,
	InstructionOperation::MultiplyRegister,
	InstructionOperation::MultiplyImmediate,
	InstructionOperation::BitwiseAndRegister,
	InstructionOperation::BitwiseAndImmediate,
	InstructionOperation::BitwiseOrRegister,
	InstructionOperation::BitwiseOrImmediate,
	InstructionOperation::SetRegister,
	InstructionOperation::SetImmediate,
	InstructionOperation::GreaterThanImmediateRegister,
	InstructionOperation::GreaterThanRegisterImmediate,
	InstructionOperation::GreaterThanRegisterRegister,
	InstructionOperation::EqualImmediateRegister,
	InstructionOperation::EqualRegisterImmediate,
	InstructionOperation::EqualRegisterRegister,
];

#[derive(Clone, Copy, Eq, PartialEq, Debug, Hash)]
enum InstructionOperation {
	AddRegister,
	AddImmediate,
	MultiplyRegister,
	MultiplyImmediate,
	BitwiseAndRegister,
	BitwiseAndImmediate,
	BitwiseOrRegister,
	BitwiseOrImmediate,
	SetRegister,
	SetImmediate,
	GreaterThanImmediateRegister,
	GreaterThanRegisterImmediate,
	GreaterThanRegisterRegister,
	EqualImmediateRegister,
	EqualRegisterImmediate,
	EqualRegisterRegister,
}

struct Instruction {
	operation: InstructionOperation,
	a: i32,
	b: i32,
	c: i32,
}

impl Instruction {
	fn apply(&self, registers: &mut [i32; 4]) {
		fn value_to_register_index(value: i32) -> Option<usize> {
			if value > -1 && value < 4 {
				Some(value as usize)
			} else {
				None
			}
		}

		let c_index = value_to_register_index(self.c).expect("could not get register for value C");

		match self.operation {
			InstructionOperation::AddRegister => {
				if let Some((a_index, b_index)) =
					value_to_register_index(self.a).zip(value_to_register_index(self.b))
				{
					registers[c_index] = registers[a_index] + registers[b_index];
				}
			}
			InstructionOperation::AddImmediate => {
				if let Some(a_index) = value_to_register_index(self.a) {
					registers[c_index] = registers[a_index] + self.b;
				}
			}
			InstructionOperation::MultiplyRegister => {
				if let Some((a_index, b_index)) =
					value_to_register_index(self.a).zip(value_to_register_index(self.b))
				{
					registers[c_index] = registers[a_index] * registers[b_index];
				}
			}
			InstructionOperation::MultiplyImmediate => {
				if let Some(a_index) = value_to_register_index(self.a) {
					registers[c_index] = registers[a_index] * self.b;
				}
			}
			InstructionOperation::BitwiseAndRegister => {
				if let Some((a_index, b_index)) =
					value_to_register_index(self.a).zip(value_to_register_index(self.b))
				{
					registers[c_index] = registers[a_index] & registers[b_index];
				}
			}
			InstructionOperation::BitwiseAndImmediate => {
				if let Some(a_index) = value_to_register_index(self.a) {
					registers[c_index] = registers[a_index] & self.b;
				}
			}
			InstructionOperation::BitwiseOrRegister => {
				if let Some((a_index, b_index)) =
					value_to_register_index(self.a).zip(value_to_register_index(self.b))
				{
					registers[c_index] = registers[a_index] | registers[b_index];
				}
			}
			InstructionOperation::BitwiseOrImmediate => {
				if let Some(a_index) = value_to_register_index(self.a) {
					registers[c_index] = registers[a_index] | self.b;
				}
			}
			InstructionOperation::SetRegister => {
				if let Some(a_index) = value_to_register_index(self.a) {
					registers[c_index] = registers[a_index];
				}
			}
			InstructionOperation::SetImmediate => {
				registers[c_index] = self.a;
			}
			InstructionOperation::GreaterThanImmediateRegister => {
				if let Some(b_index) = value_to_register_index(self.b) {
					registers[c_index] = if self.a > registers[b_index] { 1 } else { 0 };
				}
			}
			InstructionOperation::GreaterThanRegisterImmediate => {
				if let Some(a_index) = value_to_register_index(self.a) {
					registers[c_index] = if registers[a_index] > self.b { 1 } else { 0 };
				}
			}
			InstructionOperation::GreaterThanRegisterRegister => {
				if let Some((a_index, b_index)) =
					value_to_register_index(self.a).zip(value_to_register_index(self.b))
				{
					registers[c_index] = if registers[a_index] > registers[b_index] {
						1
					} else {
						0
					};
				}
			}
			InstructionOperation::EqualImmediateRegister => {
				if let Some(b_index) = value_to_register_index(self.b) {
					registers[c_index] = if self.a == registers[b_index] { 1 } else { 0 };
				}
			}
			InstructionOperation::EqualRegisterImmediate => {
				if let Some(a_index) = value_to_register_index(self.a) {
					registers[c_index] = if registers[a_index] == self.b { 1 } else { 0 };
				}
			}
			InstructionOperation::EqualRegisterRegister => {
				if let Some((a_index, b_index)) =
					value_to_register_index(self.a).zip(value_to_register_index(self.b))
				{
					registers[c_index] = if registers[a_index] == registers[b_index] {
						1
					} else {
						0
					};
				}
			}
		}
	}
}

#[derive(Default)]
struct CpuMonitorEntry {
	instruction: [i32; 4],
	before: [i32; 4],
	after: [i32; 4],
}

impl std::fmt::Display for CpuMonitorEntry {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(
			f,
			"{:?} ==({:?})=> {:?}",
			self.before, self.instruction, self.after
		)
	}
}

impl CpuMonitorEntry {
	fn behave_like_operations(&self) -> HashSet<InstructionOperation> {
		INSTRUCTION_OPERATIONS
			.iter()
			.copied()
			.filter(|operation| {
				let mut registers = self.before;
				let instruction = Instruction {
					operation: *operation,
					a: self.instruction[1],
					b: self.instruction[2],
					c: self.instruction[3],
				};
				instruction.apply(&mut registers);
				registers == self.after
			})
			.collect()
	}
}

fn try_to_parse_in_bracket_integers(input: &str) -> aoc_utils::Result<[i32; 4]> {
	let input = input.trim();
	let opening_bracket = input.find('[').ok_or("opening bracket not found")?;
	let closing_bracket = input.find(']').ok_or("closing bracket not found")?;
	let vec = input[opening_bracket + 1..closing_bracket]
		.split(',')
		.filter_map(|component| {
			let component = component.trim();
			if component.is_empty() {
				None
			} else {
				Some(component.parse::<i32>())
			}
		})
		.take(4)
		.collect::<Result<Vec<i32>, std::num::ParseIntError>>()?;
	if vec.len() < 4 {
		Err("not enough integers: needs 4".into())
	} else {
		Ok(vec.try_into().unwrap())
	}
}

fn try_to_parse_instruction(input: &str) -> aoc_utils::Result<[i32; 4]> {
	let instruction = input
		.split_whitespace()
		.map(|component| component.parse::<i32>())
		.take(4)
		.collect::<Result<Vec<i32>, std::num::ParseIntError>>()?;
	if instruction.len() < 4 {
		return Err("instruction has not enough numbers: needs 4".into());
	}
	Ok(instruction.try_into().unwrap())
}

fn try_to_parse_input(
	lines: aoc_utils::input::Lines,
) -> aoc_utils::Result<(Vec<CpuMonitorEntry>, Vec<[i32; 4]>)> {
	let mut instructions = Vec::new();

	let mut cpu_monitor_entries = Vec::new();
	let mut parse_cpu_monitor_entries = true;
	let mut empty_count = 0;
	let mut pending_cpu_monitor_entry = CpuMonitorEntry::default();

	for line in lines {
		let line = line?;

		if parse_cpu_monitor_entries {
			if line.is_empty() {
				if empty_count == 0 {
					cpu_monitor_entries.push(pending_cpu_monitor_entry);
					pending_cpu_monitor_entry = CpuMonitorEntry::default();
				}
				empty_count += 1;
				if empty_count > 2 {
					parse_cpu_monitor_entries = false;
				}
			} else {
				empty_count = 0;
				if let Some(before_string) = line.strip_prefix("Before: ") {
					pending_cpu_monitor_entry.before =
						try_to_parse_in_bracket_integers(before_string)?;
				} else if let Some(after_string) = line.strip_prefix("After: ") {
					pending_cpu_monitor_entry.after =
						try_to_parse_in_bracket_integers(after_string)?;
				} else {
					pending_cpu_monitor_entry.instruction = try_to_parse_instruction(&line)?;
				}
			}
		} else if !line.is_empty() {
			instructions.push(try_to_parse_instruction(&line)?);
		}
	}
	Ok((cpu_monitor_entries, instructions))
}

fn get_hashsets_by_intersecting_entries(
	cpu_monitor_entries: &[CpuMonitorEntry],
) -> (
	HashMap<i32, InstructionOperation>,
	Vec<HashSet<InstructionOperation>>,
) {
	let mut optcodes = HashMap::new();
	let mut hashsets = vec![Option::<HashSet<InstructionOperation>>::None; 16];
	for entry in cpu_monitor_entries {
		let current_optcode = entry.instruction[0];
		if optcodes.contains_key(&current_optcode) {
			continue;
		}

		let current_possible_operations = entry.behave_like_operations();
		match &hashsets[current_optcode as usize] {
			Some(hashset) => {
				let new_hashset = hashset
					.intersection(&current_possible_operations)
					.copied()
					.collect::<HashSet<_>>();
				if new_hashset.len() == 1 {
					optcodes.insert(current_optcode, new_hashset.iter().copied().next().unwrap());
				} else if new_hashset.is_empty() {
					panic!("hashset is empty");
				}
				hashsets[current_optcode as usize] = Some(new_hashset);
			}
			None => hashsets[current_optcode as usize] = Some(current_possible_operations),
		}
	}
	(
		optcodes,
		hashsets
			.into_iter()
			.map(|potential_hashset| {
				potential_hashset
					.expect("at this point, opt code must be identified by potential operations")
			})
			.collect(),
	)
}

fn work_out_optcodes_removing_discovered(
	optcodes: &mut HashMap<i32, InstructionOperation>,
	hashsets: &mut [HashSet<InstructionOperation>],
) {
	let mut previous_optcodes = HashMap::new();
	let mut did_remove_optcode = true;
	while optcodes.len() < 16 && (optcodes != &previous_optcodes || did_remove_optcode) {
		did_remove_optcode = false;
		previous_optcodes = optcodes.clone();
		let discovered_codes = optcodes
			.values()
			.copied()
			.collect::<Vec<InstructionOperation>>();
		for (index, hashset) in hashsets.iter_mut().enumerate() {
			for discovered_code in &discovered_codes {
				if hashset.remove(discovered_code) {
					did_remove_optcode = true;
				}
			}
			if hashset.len() == 1 {
				optcodes.insert(
					index as i32,
					hashset.iter().take(1).copied().next().unwrap(),
				);
			}
		}
	}
}

fn work_out_optcodes(
	cpu_monitor_entries: &[CpuMonitorEntry],
) -> HashMap<i32, InstructionOperation> {
	let (mut optcodes, mut hashsets) = get_hashsets_by_intersecting_entries(cpu_monitor_entries);
	work_out_optcodes_removing_discovered(&mut optcodes, &mut hashsets);

	let mut undiscovered = HashMap::new();
	for i in 0..16 {
		if !optcodes.contains_key(&i) {
			undiscovered.insert(i, hashsets[i as usize].clone());
		}
	}

	for (code, set) in undiscovered {
		eprintln!("UNDISCOVERED {}: {:?}", code, set);
	}

	optcodes
}

fn decode_instructions(
	optcodes: &HashMap<i32, InstructionOperation>,
	instructions_to_decode: &[[i32; 4]],
) -> Vec<Instruction> {
	instructions_to_decode
		.iter()
		.map(|instruction| Instruction {
			operation: *optcodes.get(&instruction[0]).unwrap(),
			a: instruction[1],
			b: instruction[2],
			c: instruction[3],
		})
		.collect()
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let (cpu_monitor_entries, instructions_to_decode) = try_to_parse_input(lines)?;
	let number_of_entries_behaving_like_three_or_more = cpu_monitor_entries
		.iter()
		.filter(|entry| entry.behave_like_operations().len() > 2)
		.count();
	println!(
		"number of entries behaving like three or more: {}",
		aoc_utils::output::highlight(number_of_entries_behaving_like_three_or_more)
	);

	let optcodes = work_out_optcodes(&cpu_monitor_entries);
	let instructions = decode_instructions(&optcodes, &instructions_to_decode);
	let mut registers = [0i32; 4];
	for instruction in instructions {
		instruction.apply(&mut registers);
	}
	println!(
		"after executing instructions register 0 contains: {}",
		aoc_utils::output::highlight(registers[0])
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{CpuMonitorEntry, InstructionOperation};
	use std::collections::HashSet;

	#[test]
	fn test_cpu_monitor_entry_behave_like_operations() {
		let entry = CpuMonitorEntry {
			before: [3, 2, 1, 1],
			instruction: [9, 2, 1, 2],
			after: [3, 2, 2, 1],
		};
		let expected = [
			InstructionOperation::MultiplyRegister,
			InstructionOperation::AddImmediate,
			InstructionOperation::SetImmediate,
		]
		.into_iter()
		.collect::<HashSet<InstructionOperation>>();
		assert_eq!(entry.behave_like_operations(), expected);
	}
}
