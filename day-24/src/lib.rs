use std::collections::{HashMap, HashSet};

pub mod army;

use army::{Army, ArmyGroup};

#[derive(Copy, Clone, Eq, PartialEq, Hash)]
struct GroupSelection {
	army_index: usize,
	group_index: usize,
}

#[derive(Copy, Clone)]
struct TargetSelection {
	attacker: GroupSelection,
	defender: GroupSelection,
}

fn get_damage(attacker: &ArmyGroup, defender: &ArmyGroup) -> i32 {
	let is_immune = defender.immunities.contains(&attacker.attack.kind);
	let is_weak = defender.weaknesses.contains(&attacker.attack.kind);
	if is_immune {
		0
	} else if is_weak {
		2 * attacker.effective_power()
	} else {
		attacker.effective_power()
	}
}

fn get_target_selections(armies: &[Army]) -> Vec<TargetSelection> {
	let mut remaining_groups = armies
		.iter()
		.enumerate()
		.flat_map(|(army_index, army)| {
			(0..army.groups.len()).map(move |group_index| GroupSelection {
				army_index,
				group_index,
			})
		})
		.collect::<HashSet<GroupSelection>>();
	let mut groups_choosing_target = remaining_groups
		.iter()
		.filter(|selection| armies[selection.army_index].groups[selection.group_index].is_alive())
		.copied()
		.collect::<Vec<GroupSelection>>();
	groups_choosing_target.sort_by(|lhs, rhs| {
		let left_group = &armies[lhs.army_index].groups[lhs.group_index];
		let right_group = &armies[rhs.army_index].groups[rhs.group_index];
		right_group
			.effective_power()
			.cmp(&left_group.effective_power())
			.then_with(|| right_group.initiative.cmp(&left_group.initiative))
	});

	let mut result = Vec::new();
	for group_choosing_target_selection in groups_choosing_target {
		let group_choosing_target = &armies[group_choosing_target_selection.army_index].groups
			[group_choosing_target_selection.group_index];
		let targetable_groups = remaining_groups
			.iter()
			.filter(|selection| selection.army_index != group_choosing_target_selection.army_index)
			.fold(
				HashMap::new(),
				|mut acc: HashMap<i32, Vec<(GroupSelection, &ArmyGroup)>>, current| {
					let group = &armies[current.army_index].groups[current.group_index];
					let damage = get_damage(group_choosing_target, group);
                    if damage < 1 || !group.is_alive() {
                        return acc;
                    }
					match acc.get_mut(&damage) {
						Some(selections) => selections.push((*current, group)),
						None => {
							acc.insert(damage, vec![(*current, group)]);
						}
					}
					acc
				},
			);
		let maximum_damage = match targetable_groups.keys().max() {
			Some(damage) => damage,
			None => continue,
		};
        if *maximum_damage < 1 {
            continue;
        }
		if let Some(target) = targetable_groups
			.get(maximum_damage)
			.unwrap()
			.iter()
			.min_by(|lhs, rhs| {
				rhs.1
					.effective_power()
					.cmp(&lhs.1.effective_power())
					.then_with(|| rhs.1.initiative.cmp(&lhs.1.initiative))
			}) {
			remaining_groups.remove(&target.0);
			result.push(TargetSelection {
				attacker: group_choosing_target_selection,
				defender: target.0,
			});
		}
	}
	result
}

fn attack(armies: &mut [Army], target_selections: &[TargetSelection]) {
	// get attackers in correct order
	let mut target_selections = target_selections.to_vec();
	target_selections.sort_by_key(|selection| {
		&armies[selection.attacker.army_index].groups[selection.attacker.group_index].initiative
	});
	target_selections.reverse();
	// performs attacks
	for target_selection in target_selections {
		let attacker = &armies[target_selection.attacker.army_index].groups
			[target_selection.attacker.group_index];
		let defender = &armies[target_selection.defender.army_index].groups
			[target_selection.defender.group_index];

		if !attacker.is_alive() {
			continue;
		}
		let damage_dealt = get_damage(attacker, defender);
		let number_of_units_to_remove = (damage_dealt / defender.units.health_points) as usize;
		armies[target_selection.defender.army_index].groups
			[target_selection.defender.group_index]
			.units
			.count = defender
			.units
			.count
			.saturating_sub(number_of_units_to_remove);
	}
}

fn fight(armies: &mut [Army]) {
	let target_selections = get_target_selections(armies);
	attack(armies, &target_selections);
}

pub fn combat(armies: &[Army]) -> Option<Army> {
	let mut armies: Vec<Army> = armies.iter().map(Clone::clone).collect();
	while armies.len() > 1 {
		let previous = armies.clone();
		fight(&mut armies);
		armies.retain(|army| !army.is_defeated());

		if armies == previous {
			return None;
		}
	}
	Some(armies.remove(0))
}

pub fn combat_boosting_reindeer(armies: &[Army]) -> (i32, Army) {
	let mut boost = 0;
	let mut armies = armies.iter().map(Clone::clone).collect::<Vec<Army>>();
	let reindeer_army_index = armies
		.iter()
		.position(|army| army.name.as_str() == "Immune System")
		.unwrap();
	let mut winning_army = combat(&armies).unwrap();
	while winning_army.name.as_str() != "Immune System" {
		boost += 1;
		for group in armies[reindeer_army_index].groups.iter_mut() {
			group.attack.damage += 1;
		}
		if let Some(army) = combat(&armies) {
			winning_army = army;
		}
	}
	(boost, winning_army)
}
