pub mod game;

pub fn parse_game(input: &str) -> Result<game::Game, &'static str> {
	game::Game::try_from(input.chars().collect::<Vec<char>>().as_slice())
}

pub fn get_remaining_health_points(game: &game::Game, winner: game::Winner) -> i32 {
	match winner {
		game::Winner::Elves => game
			.get_elves()
			.iter()
			.map(|elf| elf.get_health_points())
			.sum::<i32>(),
		game::Winner::Goblins => game
			.get_goblins()
			.iter()
			.map(|goblin| goblin.get_health_points())
			.sum::<i32>(),
	}
}

pub fn play_game(mut game: game::Game) -> (usize, game::Winner, game::Game) {
	let mut rounds = 0;
	let mut winner = game::Winner::Elves;
	println!("Initially\n{}", game);
	while {
		let current_winner = game.round();
		if let Some((new_winner, round_complete)) = current_winner {
			if round_complete {
				rounds += 1;
				println!("Round {}\n{}", rounds, game);
			}
			winner = new_winner;
			false
		} else {
			rounds += 1;
			true
		}
	} {
		println!("Round {}\n{}", rounds, game);
	}
	(rounds, winner, game)
}

pub fn play_game_until_elves_win(game: game::Game) -> (usize, i32, game::Game) {
	let mut rounds = 0;
	let mut won_game = game.clone();
	let mut elves_attack = 4;
	let mut elves_win_without_any_death = false;
	while !elves_win_without_any_death {
		let mut game_to_play = game.clone();
		game_to_play.set_elves_power_attack(elves_attack);
		let (current_rounds, current_winner, ended_game) = play_game(game_to_play);
		match current_winner {
			game::Winner::Elves => {
				if game.get_elves().len() == ended_game.get_elves().len() {
					elves_win_without_any_death = true;
				}
			}
			game::Winner::Goblins => (),
		}
		rounds = current_rounds;
		won_game = ended_game;
		elves_attack += 1;
	}
	(rounds, elves_attack - 1, won_game)
}

#[cfg(test)]
mod tests {
	use super::{
		game::Winner, get_remaining_health_points, parse_game, play_game, play_game_until_elves_win,
	};

	fn assert_game_ends_after(
		game_grid: &str,
		expected_rounds: usize,
		expected_winner: Winner,
		expected_health_points: i32,
	) {
		let game = parse_game(game_grid).expect("could not get game");
		let (rounds, winner, game) = play_game(game);
		assert_eq!(
			get_remaining_health_points(&game, winner.clone()),
			expected_health_points
		);
		assert_eq!(rounds, expected_rounds);
		assert_eq!(winner, expected_winner);
	}

	#[test]
	fn test_play_game() {
		assert_game_ends_after(
			r#"#########
#G......#
#.E.#...#
#..##..G#
#...##..#
#...#...#
#.G...G.#
#.....G.#
#########"#,
			20,
			Winner::Goblins,
			937,
		);
		assert_game_ends_after(
			r#"#######
#.G...#
#...EG#
#.#.#G#
#..G#E#
#.....#
#######"#,
			47,
			Winner::Goblins,
			590,
		);

		assert_game_ends_after(
			r#"#######
#G..#E#
#E#E.E#
#G.##.#
#...#E#
#...E.#
#######"#,
			37,
			Winner::Elves,
			982,
		);

		assert_game_ends_after(
			r#"#######
#E..EG#
#.#G.E#
#E.##E#
#G..#.#
#..E#.#
#######"#,
			46,
			Winner::Elves,
			859,
		);

		assert_game_ends_after(
			r#"#######
#E.G#.#
#.#G..#
#G.#.G#
#G..#.#
#...E.#
#######"#,
			35,
			Winner::Goblins,
			793,
		);

		assert_game_ends_after(
			r#"#######
#.E...#
#.#..G#
#.###.#
#E#G#G#
#...#G#
#######"#,
			54,
			Winner::Goblins,
			536,
		);
	}

	fn assert_game_ends_after_with_elves_attack(
		game_grid: &str,
		expected_rounds: usize,
		expected_attack_power: i32,
		expected_health_points: i32,
	) {
		let game = parse_game(game_grid).expect("could not get game");
		let (rounds, attack_power, game) = play_game_until_elves_win(game);
		assert_eq!(game.winner(), Some(Winner::Elves));
		assert_eq!(
			get_remaining_health_points(&game, Winner::Elves),
			expected_health_points
		);
		assert_eq!(attack_power, expected_attack_power);
		assert_eq!(rounds, expected_rounds);
	}

	#[test]
	fn test_play_game_until_elves_win_without_any_death() {
		assert_game_ends_after_with_elves_attack(
			r#"#######
#.G...#
#...EG#
#.#.#G#
#..G#E#
#.....#
#######"#,
			29,
			15,
			172,
		);

		assert_game_ends_after_with_elves_attack(
			r#"#######
#E..EG#
#.#G.E#
#E.##E#
#G..#.#
#..E#.#
#######"#,
			33,
			4,
			948,
		);

		assert_game_ends_after_with_elves_attack(
			r#"#######
#E.G#.#
#.#G..#
#G.#.G#
#G..#.#
#...E.#
#######"#,
			37,
			15,
			94,
		);

		assert_game_ends_after_with_elves_attack(
			r#"#######
#.E...#
#.#..G#
#.###.#
#E#G#G#
#...#G#
#######"#,
			39,
			12,
			166,
		);

		assert_game_ends_after_with_elves_attack(
			r#"#########
#G......#
#.E.#...#
#..##..G#
#...##..#
#...#...#
#.G...G.#
#.....G.#
#########"#,
			30,
			34,
			38,
		);
	}
}
