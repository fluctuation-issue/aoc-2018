use day_15::game::{Game, Winner};
use day_15::{get_remaining_health_points, parse_game, play_game, play_game_until_elves_win};

struct Outcome {
	full_rounds: usize,
	remaining_health_points: i32,
}

impl Outcome {
	fn score(&self) -> usize {
		self.full_rounds * self.remaining_health_points as usize
	}
}

impl std::fmt::Display for Outcome {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(
			f,
			"Outcome: \x1b[33m{}\x1b[0m * \x1b[33m{}\x1b[0m = \x1b[34m{}\x1b[0m",
			self.full_rounds,
			self.remaining_health_points,
			self.score()
		)
	}
}

fn part_1(game: &Game) -> (&'static str, Outcome) {
	let start_game = game.clone();
	let (full_rounds, winner, game) = play_game(start_game);

	let winner_name = match winner {
		Winner::Elves => "\x1b[32mElves\x1b[0m",
		Winner::Goblins => "\x1b[31mGoblins\x1b[0m",
	};
	let remaining_health_points = get_remaining_health_points(&game, winner);
	(
		winner_name,
		Outcome {
			full_rounds,
			remaining_health_points,
		},
	)
}

fn part_2(game: &Game) -> (i32, Outcome) {
	let (full_rounds, attack_power, game) = play_game_until_elves_win(game.clone());
	let remaining_health_points = get_remaining_health_points(&game, Winner::Elves);
	(
		attack_power,
		Outcome {
			full_rounds,
			remaining_health_points,
		},
	)
}

fn main() -> aoc_utils::Result {
	let input = aoc_utils::input::read_lines_to_vec()?.join("\n");
	let game = parse_game(&input)?;

	let (part_1_winner_name, part_1_outcome) = part_1(&game);
	let (part_2_attack_power, part_2_outcome) = part_2(&game);

	eprintln!();
	eprintln!("=================================================================");
	eprintln!("PART 1");
	eprintln!(
		"Game ended after {} full rounds\n{} win with total {} health points left",
		part_1_outcome.full_rounds, part_1_winner_name, part_1_outcome.remaining_health_points
	);
	println!("Combat outcome: {}", aoc_utils::output::highlight(part_1_outcome));

	eprintln!();
	eprintln!("=================================================================");
	eprintln!("PART 2");
	eprintln!(
		"Elves needed an attack power of {} to win without a single death.\nGame ended after {} full rounds\nElves have {} health points left.",
		part_2_attack_power,
		part_2_outcome.full_rounds, part_2_outcome.remaining_health_points
	);
	println!("New combat outcome: {}", aoc_utils::output::highlight(part_2_outcome));

	Ok(())
}
