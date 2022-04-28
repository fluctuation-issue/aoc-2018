const REGISTERS_COUNT: usize = 6;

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

impl std::str::FromStr for InstructionOperation {
	type Err = &'static str;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		match string {
			"addr" => Ok(Self::AddRegister),
			"addi" => Ok(Self::AddImmediate),
			"mulr" => Ok(Self::MultiplyRegister),
			"muli" => Ok(Self::MultiplyImmediate),
			"banr" => Ok(Self::BitwiseAndRegister),
			"bani" => Ok(Self::BitwiseAndImmediate),
			"borr" => Ok(Self::BitwiseOrRegister),
			"bori" => Ok(Self::BitwiseOrImmediate),
			"setr" => Ok(Self::SetRegister),
			"seti" => Ok(Self::SetImmediate),
			"gtir" => Ok(Self::GreaterThanImmediateRegister),
			"gtri" => Ok(Self::GreaterThanRegisterImmediate),
			"gtrr" => Ok(Self::GreaterThanRegisterRegister),
			"eqir" => Ok(Self::EqualImmediateRegister),
			"eqri" => Ok(Self::EqualRegisterImmediate),
			"eqrr" => Ok(Self::EqualRegisterRegister),
			_ => Err("operation is not supported"),
		}
	}
}

#[derive(Clone, Copy)]
pub struct Instruction {
	operation: InstructionOperation,
	a: i32,
	b: i32,
	c: i32,
}

impl std::str::FromStr for Instruction {
	type Err = &'static str;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		let mut components = string.split_whitespace();
		let operation =
			InstructionOperation::from_str(components.next().ok_or("operation not provided")?)?;
		let values = components
			.take(3)
			.map(|component| component.parse::<i32>())
			.collect::<Result<Vec<i32>, std::num::ParseIntError>>()
			.map_err(|_| "instruction values must be integers")?;
		if values.len() < 3 {
			Err("not enough instruction values")
		} else {
			Ok(Self {
				operation,
				a: values[0],
				b: values[1],
				c: values[2],
			})
		}
	}
}

impl Instruction {
	fn apply(&self, registers: &mut [i32; REGISTERS_COUNT]) {
		fn value_to_register_index(value: i32) -> Option<usize> {
			if value > -1 && value < REGISTERS_COUNT as i32 {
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

#[derive(Clone)]
pub struct Program {
	instructions: Vec<Instruction>,
}

impl Program {
	pub fn new(instructions: &[Instruction]) -> Self {
		Self {
			instructions: instructions.iter().copied().collect(),
		}
	}
}

pub struct Device {
	instruction_pointer: usize,
	registers: [i32; REGISTERS_COUNT],
	program: Program,
}

impl Device {
	pub fn new(instruction_pointer: usize, program: Program) -> Self {
		Self {
			instruction_pointer,
			registers: [0; REGISTERS_COUNT],
			program,
		}
	}

	pub fn run(&mut self) {
		while !self.is_done() {
			self.step();
		}
	}

	pub fn current_instruction_index(&self) -> i32 {
		self.registers[self.instruction_pointer]
	}

	pub fn is_done(&self) -> bool {
		let current_instruction_index = self.current_instruction_index();
		current_instruction_index < 0
			|| current_instruction_index as usize + 1 > self.program.instructions.len()
	}

	pub fn set_register(&mut self, index: usize, value: i32) {
		if index < REGISTERS_COUNT {
			self.registers[index] = value;
		}
	}

	pub fn step(&mut self) {
		if self.is_done() {
			return;
		}
		let current_instruction_index = self.current_instruction_index() as usize;
		let current_instruction = self.program.instructions[current_instruction_index];
		current_instruction.apply(&mut self.registers);
		self.set_instruction_pointer_relative(1);
	}

	fn set_instruction_pointer_relative(&mut self, offset: i32) {
		self.registers[self.instruction_pointer as usize] += offset;
	}

	pub fn get_registers(&self) -> &[i32; REGISTERS_COUNT] {
		&self.registers
	}
}
