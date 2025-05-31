fn play_marble_game(players: usize, last_marble_value: u32) -> u32 {
	let mut player_scores = vec![0; players];
	let mut marbles = Vec::with_capacity(last_marble_value as usize);
	marbles.push(0);
	let mut current_marble_index = 0;
	let mut current_player = 0;
	eprintln!();
	for marble in 1..=last_marble_value {
		eprintln!("\x1b[1A\x1b[1Kmarble {} / {}", marble, last_marble_value);
		if marble % 23 > 0 {
			let new_marble_index = (current_marble_index + 1) % marbles.len() + 1;
			marbles.insert(new_marble_index, marble);
			current_marble_index = new_marble_index;
		} else {
			player_scores[current_player] += marble;
			let marble_to_remove_index = (marbles.len() + current_marble_index - 7) % marbles.len();
			let removed_marble = marbles.remove(marble_to_remove_index);
			player_scores[current_player] += removed_marble;
			current_marble_index = marble_to_remove_index;
		}

		current_player = (current_player + 1) % players;
	}
	*player_scores.iter().max().unwrap()
}

fn play_marble_game_v2(players: usize, last_marble_value: u32) -> u32 {
	use day_09::CircularLinkedList;

	let mut player_scores = vec![0; players];
	let mut marbles = CircularLinkedList::new();
	marbles.push(0);
	let mut current_player = 0;
	eprintln!();
	for marble in 1..=last_marble_value {
		eprintln!("\x1b[1A\x1b[1Kmarble {} / {}", marble, last_marble_value);
		if marble % 23 > 0 {
			marbles.move_right();
			marbles.push(marble);
		} else {
			player_scores[current_player] += marble;
			marbles.move_left_by(7);
			let removed_marble = marbles.pop_current().unwrap();
			marbles.move_right();
			player_scores[current_player] += removed_marble;
		}

		current_player = (current_player + 1) % players;
	}
	*player_scores.iter().max().unwrap()
}

fn parse_game_settings(line: &str) -> Result<(usize, u32), String> {
	let mut words = line.split_whitespace();
	let players = words
		.next()
		.ok_or("players count not provided")?
		.parse::<usize>()
		.map_err(|_| "could not parse players score")?;
	for expected in ["players;", "last", "marble", "is", "worth"] {
		match words.next() {
			Some(word) => {
				if word != expected {
					return Err(format!("found `{}` but `{}` was expected", word, expected));
				}
			}
			None => return Err(format!("did not find expected word {}", expected)),
		}
	}
	let last_marble_value = words
		.next()
		.ok_or("last marble value not provided")?
		.parse::<u32>()
		.map_err(|_| "could not parse last marble value")?;
	Ok((players, last_marble_value))
}

fn main() -> aoc_utils::Result {
	let line = aoc_utils::input::read_lines()?
		.next()
		.ok_or("could not get first line")??;
	let (players, last_marble_value) = parse_game_settings(&line)?;
	let high_score = play_marble_game(players, last_marble_value);
	println!("the winner of the marble game involving {} players until marble with value {} has reached score {}", players, last_marble_value, aoc_utils::output::highlight(high_score));

	let high_score = play_marble_game_v2(players, last_marble_value * 100);
	println!(
		"the new high score is {}",
		aoc_utils::output::highlight(high_score)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{play_marble_game, play_marble_game_v2};

	#[test]
	fn test_play_marble_game() {
		assert_eq!(play_marble_game(9, 25), 32);
		assert_eq!(play_marble_game(10, 1618), 8317);
		assert_eq!(play_marble_game(13, 7999), 146373);
		assert_eq!(play_marble_game(17, 1104), 2764);
		assert_eq!(play_marble_game(21, 6111), 54718);
		assert_eq!(play_marble_game(30, 5807), 37305);
	}

	#[test]
	fn test_play_marble_game_v2() {
		assert_eq!(play_marble_game_v2(9, 25), 32);
		assert_eq!(play_marble_game_v2(10, 1618), 8317);
		assert_eq!(play_marble_game_v2(13, 7999), 146373);
		assert_eq!(play_marble_game_v2(17, 1104), 2764);
		assert_eq!(play_marble_game_v2(21, 6111), 54718);
		assert_eq!(play_marble_game_v2(30, 5807), 37305);
	}
}
