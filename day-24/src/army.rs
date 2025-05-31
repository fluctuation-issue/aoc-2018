#[derive(Eq, PartialEq, Debug, Clone)]
pub struct Army {
	pub name: String,
	pub groups: Vec<ArmyGroup>,
}

impl Army {
    pub fn groups(&self) -> &[ArmyGroup] {
        &self.groups
    }

	pub fn is_defeated(&self) -> bool {
		!self.groups.iter().any(|group| group.is_alive())
	}
}

#[derive(Eq, PartialEq, Debug)]
pub enum ParseArmyError {
	NameMissing,
	NoGroups,
	ParseGroup(ParseArmyGroupError),
}

impl std::fmt::Display for ParseArmyError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::NameMissing => write!(f, "army name is missing"),
			Self::NoGroups => write!(f, "army has no groups"),
			Self::ParseGroup(group_error) => write!(f, "error parsing army group: {}", group_error),
		}
	}
}

impl std::error::Error for ParseArmyError {}

impl std::str::FromStr for Army {
	type Err = ParseArmyError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		let mut lines = string.split('\n').filter_map(|line| {
			let line = line.trim();
			if line.is_empty() {
				None
			} else {
				Some(line)
			}
		});
		let name = lines.next().ok_or(Self::Err::NameMissing)?.trim();
		let name = String::from(name.strip_suffix(':').unwrap_or(name));
		let groups = lines
			.map(ArmyGroup::from_str)
			.collect::<Result<Vec<ArmyGroup>, ParseArmyGroupError>>()
			.map_err(Self::Err::ParseGroup)?;
		if groups.is_empty() {
			Err(Self::Err::NoGroups)
		} else {
			Ok(Self { name, groups })
		}
	}
}

#[derive(Eq, PartialEq, Debug, Clone)]
pub struct ArmyGroup {
	pub units: Units,
	pub attack: Attack,
	pub initiative: i32,
	pub immunities: Vec<String>,
	pub weaknesses: Vec<String>,
}

impl ArmyGroup {
    pub fn units_count(&self) -> usize {
        self.units.count
    }

	pub fn effective_power(&self) -> i32 {
		self.units.count as i32 * self.attack.damage
	}

	pub fn is_alive(&self) -> bool {
		self.units.count > 0
	}
}

#[derive(Eq, PartialEq, Debug)]
pub enum ParseArmyGroupError {
	NumberOfUnitsMissing,
	HealthPointsMissing,
	AttackMissing,
	InitiativeMissing,
	ParseWord(WordError),
	ParseAttack(ParseAttackError),
	ParseInt(std::num::ParseIntError),
}

impl std::fmt::Display for ParseArmyGroupError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::NumberOfUnitsMissing => write!(f, "army group number of units is missing"),
			Self::HealthPointsMissing => write!(f, "army group health points is missing"),
			Self::AttackMissing => write!(f, "army group attack is missing"),
			Self::InitiativeMissing => write!(f, "army group initiative is missing"),
			Self::ParseWord(parse_word_error) => {
				write!(f, "error parsing army group word: {}", parse_word_error)
			}
			Self::ParseAttack(parse_attack_error) => {
				write!(f, "error parsing army group attack: {}", parse_attack_error)
			}
			Self::ParseInt(parse_int_error) => {
				write!(f, "error parsing army group integer: {}", parse_int_error)
			}
		}
	}
}

impl std::error::Error for ParseArmyGroupError {}

#[derive(Eq, PartialEq, Debug)]
pub enum WordError {
	Missing,
	Invalid { expected: String, found: String },
}

impl std::fmt::Display for WordError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Missing => write!(f, "word is missing"),
			Self::Invalid { expected, found } => {
				write!(f, "found word  {}` whilst expecting `{}`", found, expected)
			}
		}
	}
}

impl std::error::Error for WordError {}

impl std::str::FromStr for ArmyGroup {
	type Err = ParseArmyGroupError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		let mut words = string.split_whitespace().peekable();
		let number_of_units = words
			.next()
			.ok_or(Self::Err::NumberOfUnitsMissing)?
			.parse::<usize>()
			.map_err(Self::Err::ParseInt)?;

		expect_word(&mut words, "units").map_err(Self::Err::ParseWord)?;
		expect_word(&mut words, "each").map_err(Self::Err::ParseWord)?;
		expect_word(&mut words, "with").map_err(Self::Err::ParseWord)?;

		let units_health_points = words
			.next()
			.ok_or(Self::Err::HealthPointsMissing)?
			.parse::<i32>()
			.map_err(Self::Err::ParseInt)?;

		expect_word(&mut words, "hit").map_err(Self::Err::ParseWord)?;
		expect_word(&mut words, "points").map_err(Self::Err::ParseWord)?;

		// weaknesses and immunities
		let mut weaknesses = Vec::new();
		let mut immunities = Vec::new();
		if words
			.peek()
			.filter(|next_word| next_word.starts_with('('))
			.is_some()
		{
			let mut optional_weaknesses = Vec::new();
			while let Some(word) = words.next_if(|word| !word.ends_with(')')) {
				optional_weaknesses.push(word);
			}
			if let Some(word) = words.next() {
				optional_weaknesses.push(word);
			}

			let optional_weaknesses_string = optional_weaknesses.join(" ");
			let optional_weaknesses_string = optional_weaknesses_string
				.strip_prefix('(')
				.unwrap()
				.strip_suffix(')')
				.unwrap();
			let components = optional_weaknesses_string.split(';');
			for component in components {
				if let Some(weaknesses_list_string) = component.trim().strip_prefix("weak to") {
					weaknesses = weaknesses_list_string
						.trim()
						.split(',')
						.filter_map(|weakness| {
							let weakness = weakness.trim();
							if weakness.is_empty() {
								None
							} else {
								Some(String::from(weakness))
							}
						})
						.collect();
				} else if let Some(immunities_list_string) =
					component.trim().strip_prefix("immune to")
				{
					immunities = immunities_list_string
						.trim()
						.split(',')
						.filter_map(|immunity| {
							let immunity = immunity.trim();
							if immunity.is_empty() {
								None
							} else {
								Some(String::from(immunity))
							}
						})
						.collect();
				}
			}
		}

		expect_word(&mut words, "with").map_err(Self::Err::ParseWord)?;
		expect_word(&mut words, "an").map_err(Self::Err::ParseWord)?;
		expect_word(&mut words, "attack").map_err(Self::Err::ParseWord)?;
		expect_word(&mut words, "that").map_err(Self::Err::ParseWord)?;
		expect_word(&mut words, "does").map_err(Self::Err::ParseWord)?;

		let attack = match words.next().zip(words.next()) {
			Some((damage, kind)) => {
				Attack::from_str(&format!("{} {}", damage, kind)).map_err(Self::Err::ParseAttack)?
			}
			None => return Err(Self::Err::AttackMissing),
		};

		expect_word(&mut words, "damage").map_err(Self::Err::ParseWord)?;
		expect_word(&mut words, "at").map_err(Self::Err::ParseWord)?;
		expect_word(&mut words, "initiative").map_err(Self::Err::ParseWord)?;

		let initiative = words
			.next()
			.ok_or(Self::Err::InitiativeMissing)?
			.parse::<i32>()
			.map_err(Self::Err::ParseInt)?;

		Ok(Self {
			units: Units {
				count: number_of_units,
				health_points: units_health_points,
			},
			attack,
			initiative,
			weaknesses,
			immunities,
		})
	}
}

fn expect_word<S: AsRef<str>, I: std::iter::Iterator<Item = S>>(
	iterator: &mut I,
	expected: &str,
) -> Result<(), WordError> {
	match iterator.next() {
		None => Err(WordError::Missing),
		Some(found) => {
			if found.as_ref() == expected {
				Ok(())
			} else {
				Err(WordError::Invalid {
					expected: String::from(expected),
					found: String::from(found.as_ref()),
				})
			}
		}
	}
}

#[derive(Eq, PartialEq, Debug, Copy, Clone)]
pub struct Units {
	pub count: usize,
	pub health_points: i32,
}

#[derive(Eq, PartialEq, Debug, Clone)]
pub struct Attack {
	pub kind: String,
	pub damage: i32,
}

#[derive(Eq, PartialEq, Debug)]
pub enum ParseAttackError {
	DamageNegative,
	DamageNull,
	DamageMissing,
	KindMissing,
	ParseInt(std::num::ParseIntError),
}

impl std::fmt::Display for ParseAttackError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::DamageNegative => write!(f, "attack damage can not be negative"),
			Self::DamageNull => write!(f, "attack damage can not be null"),
			Self::DamageMissing => write!(f, "attack damage is missing"),
			Self::KindMissing => write!(f, "attack kind is missing"),
			Self::ParseInt(parse_int_error) => {
				write!(f, "error parsing attack damage: {}", parse_int_error)
			}
		}
	}
}

impl std::error::Error for ParseAttackError {}

impl std::str::FromStr for Attack {
	type Err = ParseAttackError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		let mut words = string.split_whitespace();
		let damage_string = words.next().ok_or(Self::Err::DamageMissing)?;
		let damage = damage_string.parse::<i32>().map_err(Self::Err::ParseInt)?;
		let kind = String::from(words.next().ok_or(Self::Err::KindMissing)?);
		match damage {
			0 => Err(Self::Err::DamageNull),
			_ if damage < 0 => Err(Self::Err::DamageNegative),
			_ => Ok(Self { kind, damage }),
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{
		Army, ArmyGroup, Attack, ParseArmyError, ParseArmyGroupError, ParseAttackError, Units,
		WordError,
	};
	use std::str::FromStr;

	#[test]
	fn parse_attack_error_damage_missing() {
		assert_eq!(Attack::from_str(""), Err(ParseAttackError::DamageMissing));
	}

	#[test]
	fn parse_attack_error_parse_int() {
		assert!(matches!(
			Attack::from_str("test"),
			Err(ParseAttackError::ParseInt(_))
		));
	}

	#[test]
	fn parse_attack_error_kind_missing() {
		assert_eq!(Attack::from_str("13"), Err(ParseAttackError::KindMissing));
	}

	#[test]
	fn parse_attack_error_damage_null() {
		assert_eq!(Attack::from_str("0 a"), Err(ParseAttackError::DamageNull));
	}

	#[test]
	fn parse_attack_error_damage_negative() {
		assert_eq!(
			Attack::from_str("-2 a"),
			Err(ParseAttackError::DamageNegative)
		);
	}

	#[test]
	fn parse_attack() {
		assert_eq!(
			Attack::from_str("2 fire"),
			Ok(Attack {
				damage: 2,
				kind: String::from("fire")
			})
		);
	}

	#[test]
	fn parse_army_group_error_number_of_units_missing() {
		assert_eq!(
			ArmyGroup::from_str(""),
			Err(ParseArmyGroupError::NumberOfUnitsMissing)
		);
	}

	#[test]
	fn parse_army_group_error_parse_int() {
		assert!(matches!(
			ArmyGroup::from_str("hello"),
			Err(ParseArmyGroupError::ParseInt(_))
		));

		assert!(matches!(
			ArmyGroup::from_str("40 units each with twelve"),
			Err(ParseArmyGroupError::ParseInt(_))
		));

		assert!(matches!(
			ArmyGroup::from_str("40 units each with 12 hit points with an attack that does 4 water damage at initiative ERROR"),
			Err(ParseArmyGroupError::ParseInt(_))
		));
	}

	#[test]
	fn parse_army_group_error_parse_word() {
		// missing
		let inputs_resulting_in_missing_error = [
			"40",
			"40 units",
			"40 units each",
			"40 units each with 100 hit",
			"40 units each with 100 hit points",
			"40 units each with 100 hit points with",
			"40 units each with 100 hit points with an",
			"40 units each with 100 hit points with an attack",
			"40 units each with 100 hit points with an attack that",
			"40 units each with 100 hit points with an attack that does 40 fire",
			"40 units each with 100 hit points with an attack that does 40 fire damage",
			"40 units each with 100 hit points with an attack that does 40 fire damage at",
		];
		for input in inputs_resulting_in_missing_error {
			assert_eq!(
				ArmyGroup::from_str(input),
				Err(ParseArmyGroupError::ParseWord(WordError::Missing))
			);
		}

		// invalid
		assert_eq!(
			ArmyGroup::from_str("40 unicorns"),
			Err(ParseArmyGroupError::ParseWord(WordError::Invalid {
				expected: String::from("units"),
				found: String::from("unicorns"),
			}))
		);
	}

	#[test]
	fn parse_army_group_error_health_points_missing() {
		assert_eq!(
			ArmyGroup::from_str("10 units each with"),
			Err(ParseArmyGroupError::HealthPointsMissing)
		);
	}

	#[test]
	fn parse_army_group_error_attack_missing() {
		assert_eq!(
			ArmyGroup::from_str("10 units each with 100 hit points with an attack that does"),
			Err(ParseArmyGroupError::AttackMissing)
		);
		assert_eq!(
			ArmyGroup::from_str("10 units each with 100 hit points with an attack that does null"),
			Err(ParseArmyGroupError::AttackMissing)
		);
	}

	#[test]
	fn parse_army_group_error_initiative_missing() {
		assert_eq!(
			ArmyGroup::from_str("10 units each with 100 hit points with an attack that does 45 electric damage at initiative"),
			Err(ParseArmyGroupError::InitiativeMissing)
		);
	}

	#[test]
	fn parse_army_group() {
		assert_eq!(
			ArmyGroup::from_str("3 units each with 99 hit points with an attack that does 3 fire damage at initiative 12"),
			Ok(ArmyGroup {
				units: Units { count: 3, health_points: 99 },
				attack: Attack { damage: 3, kind: String::from("fire") },
				initiative: 12,
				weaknesses: vec![],
				immunities: vec![],
			})
		);

		assert_eq!(
			ArmyGroup::from_str("3 units each with 99 hit points (weak to cold) with an attack that does 3 fire damage at initiative 12"),
			Ok(ArmyGroup {
				units: Units { count: 3, health_points: 99 },
				attack: Attack { damage: 3, kind: String::from("fire") },
				initiative: 12,
				weaknesses: vec![String::from("cold")],
				immunities: vec![],
			})
		);

		assert_eq!(
			ArmyGroup::from_str("3 units each with 99 hit points (weak to cold, water) with an attack that does 3 fire damage at initiative 12"),
			Ok(ArmyGroup {
				units: Units { count: 3, health_points: 99 },
				attack: Attack { damage: 3, kind: String::from("fire") },
				initiative: 12,
				weaknesses: vec![String::from("cold"), String::from("water")],
				immunities: vec![],
			})
		);

		assert_eq!(
			ArmyGroup::from_str("3 units each with 99 hit points (immune to heat, fire, air) with an attack that does 3 fire damage at initiative 12"),
			Ok(ArmyGroup {
				units: Units { count: 3, health_points: 99 },
				attack: Attack { damage: 3, kind: String::from("fire") },
				initiative: 12,
				weaknesses: vec![],
				immunities: vec![String::from("heat"), String::from("fire"), String::from("air")],
			})
		);

		assert_eq!(
			ArmyGroup::from_str("3 units each with 99 hit points (immune to heat, fire, air; weak to cold) with an attack that does 3 fire damage at initiative 12"),
			Ok(ArmyGroup {
				units: Units { count: 3, health_points: 99 },
				attack: Attack { damage: 3, kind: String::from("fire") },
				initiative: 12,
				weaknesses: vec![String::from("cold")],
				immunities: vec![String::from("heat"), String::from("fire"), String::from("air")],
			})
		);
	}

	#[test]
	fn parse_army_error_name_missing() {
		assert_eq!(Army::from_str(""), Err(ParseArmyError::NameMissing));
	}

	#[test]
	fn parse_army_error_no_groups() {
		assert_eq!(Army::from_str("test"), Err(ParseArmyError::NoGroups));
	}

	#[test]
	fn parse_army_error_parse_army_group() {
		assert_eq!(
			Army::from_str("test\n89"),
			Err(ParseArmyError::ParseGroup(ParseArmyGroupError::ParseWord(
				WordError::Missing
			)))
		);
	}

	#[test]
	fn parse_army() {
		assert_eq!(
			Army::from_str("test\n3 units each with 99 hit points (immune to heat, fire, air; weak to cold) with an attack that does 3 fire damage at initiative 12"),
			Ok(
				Army {
					name: String::from("test"),
					groups: vec![
							ArmyGroup {
							units: Units { count: 3, health_points: 99 } ,
							attack: Attack { damage: 3, kind: String::from("fire") },
							initiative: 12,
							weaknesses: vec![String::from("cold")],
							immunities: vec![String::from("heat"), String::from("fire"), String::from("air")],
						}
					]
				}
			)
		);
	}

	#[test]
	fn test_army_group_effective_power() {
		let group = ArmyGroup::from_str("18 units each with 729 hit points (weak to fire; immune to cold, slashing) with an attack that does 8 radiation damage at initiative 10").expect("could not parse example army group");
		assert_eq!(group.effective_power(), 144);
	}
}
