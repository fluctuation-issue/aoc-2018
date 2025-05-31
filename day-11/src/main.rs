const GRID_SIZE: usize = 300;

fn get_cell_power_level(grid_serial_number: i32, x: i32, y: i32) -> i32 {
	let rack_id = x + 10;
	let power_level = (rack_id * y + grid_serial_number) * rack_id;
	let hundreds_digit = (power_level / 100) % 10;
	hundreds_digit - 5
}

fn generate_square_coordinates(square_size: i32) -> impl std::iter::Iterator<Item = (i32, i32)> {
	(0..square_size * square_size).map(move |i| (i % square_size, i / square_size))
}

fn generate_grid(grid_serial_number: i32) -> Vec<i32> {
	let mut grid = vec![0; GRID_SIZE * GRID_SIZE];
	for (x, y) in generate_square_coordinates(GRID_SIZE as i32) {
		let grid_index = x as usize + y as usize * GRID_SIZE;
		let power_level = get_cell_power_level(grid_serial_number, x + 1, y + 1);
		grid[grid_index] = power_level;
	}
	grid
}

fn find_best_power_region(grid_serial_number: i32, square_size: i32) -> (i32, i32, i32) {
	let grid = generate_grid(grid_serial_number);
	let travel_size = GRID_SIZE as i32 - square_size;
	let (top_left_x, top_left_y, total_power) = generate_square_coordinates(travel_size)
		.map(|(x, y)| {
			(
				x,
				y,
				generate_square_coordinates(square_size)
					.map(|(x_offset, y_offset)| {
						grid[(x + x_offset + (y + y_offset) * GRID_SIZE as i32) as usize]
					})
					.sum::<i32>(),
			)
		})
		.max_by_key(|(_, _, total_power)| *total_power)
		.expect("did not find coordinates");
	(top_left_x + 1, top_left_y + 1, total_power)
}

fn get_grid_sum_up_table(grid: &[i32], width: usize, height: usize) -> Vec<i32> {
	let mut result: Vec<i32> = grid.to_vec();
	for x in 1..width {
		result[x] += result[x - 1];
	}
	for y in 1..height {
		result[y * width] += result[(y - 1) * width];
	}
	for y in 1..height {
		for x in 1..width {
			let top = result[x + (y - 1) * width];
			let left = result[x - 1 + y * width];
			let top_left = result[x - 1 + (y - 1) * width];
			result[x + y * width] += top + left - top_left;
		}
	}
	result
}

fn get_sum(grid_sum_up_table: &[i32], width: usize, x: usize, y: usize, square_size: usize) -> i32 {
	if square_size == 1 {
		grid_sum_up_table[x + y * width]
	} else if x == 0 && y == 0 {
		grid_sum_up_table[(square_size - 1) + (square_size - 1) * width]
	} else if x == 0 {
		grid_sum_up_table[square_size - 1 + (y + square_size - 1) * width]
			- grid_sum_up_table[square_size - 1 + (y - 1) * width]
	} else if y == 0 {
		grid_sum_up_table[x + square_size - 1 + (square_size - 1) * width]
			- grid_sum_up_table[x - 1 + (square_size - 1) * width]
	} else {
		let bottom_right = grid_sum_up_table[(x + square_size - 1) + (y + square_size - 1) * width];
		let top_left = grid_sum_up_table[(x - 1) + (y - 1) * width];
		let top_right = grid_sum_up_table[(x + square_size - 1) + (y - 1) * width];
		let bottom_left = grid_sum_up_table[(x - 1) + (y + square_size - 1) * width];
		bottom_right + top_left - bottom_left - top_right
	}
}

fn find_best_power_region_any_size(grid_serial_number: i32) -> (i32, i32, i32, i32) {
	let grid = generate_grid(grid_serial_number);
	let grid_sum_up_table = get_grid_sum_up_table(&grid, GRID_SIZE, GRID_SIZE);
	let mut max_power = i32::MIN;
	let mut max_x = 0;
	let mut max_y = 0;
	let mut max_square_size = 0;
	for square_size in 1..=GRID_SIZE {
		for y in 0..(GRID_SIZE - square_size) {
			for x in 0..(GRID_SIZE - square_size) {
				let current_sum = get_sum(&grid_sum_up_table, GRID_SIZE, x, y, square_size);
				if current_sum > max_power {
					max_power = current_sum;
					max_x = x + 1;
					max_y = y + 1;
					max_square_size = square_size;
				}
			}
		}
	}
	(
		max_x as i32,
		max_y as i32,
		max_square_size as i32,
		max_power,
	)
}

fn main() -> aoc_utils::Result {
	let grid_serial_number = aoc_utils::input::read_lines()?
		.next()
		.ok_or("could not read input first line")??
		.parse::<i32>()
		.map_err(|_| "could not parse grid serial number to integer")?;
	let max_power_top_left = find_best_power_region(grid_serial_number, 3);
	println!(
		"the 3x3 square with max power level is located at {}",
		aoc_utils::output::highlight(format!("{},{}", max_power_top_left.0, max_power_top_left.1)),
	);

	let (max_x, max_y, square_size, _) = find_best_power_region_any_size(grid_serial_number);
	println!(
		"the {}x{} square with max power level is noted at {}",
		square_size,
		square_size,
		aoc_utils::output::highlight(format!("{},{},{}", max_x, max_y, square_size)),
	);
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{
		find_best_power_region, find_best_power_region_any_size, get_cell_power_level,
		get_grid_sum_up_table,
	};

	#[test]
	fn test_cell_power_level() {
		assert_eq!(get_cell_power_level(8, 3, 5), 4);
		assert_eq!(get_cell_power_level(57, 122, 79), -5);
		assert_eq!(get_cell_power_level(39, 217, 196), 0);
		assert_eq!(get_cell_power_level(71, 101, 153), 4);
	}

	#[test]
	fn test_find_best_power_region() {
		assert_eq!(find_best_power_region(18, 3), (33, 45, 29));
		assert_eq!(find_best_power_region(42, 3), (21, 61, 30));
	}

	#[test]
	fn test_get_grid_sum_up_table() {
		let grid = vec![
			31, 2, 4, 33, 5, 36, 12, 26, 9, 10, 29, 25, 13, 17, 21, 22, 20, 18, 24, 23, 15, 16, 14,
			19, 30, 8, 28, 27, 11, 7, 1, 35, 34, 3, 32, 6,
		];
		assert_eq!(
			get_grid_sum_up_table(&grid, 6, 6),
			vec![
				31, 33, 37, 70, 75, 111, 43, 71, 84, 127, 161, 222, 56, 101, 135, 200, 254, 333,
				80, 148, 197, 278, 346, 444, 110, 186, 263, 371, 450, 555, 111, 222, 333, 444, 555,
				666
			]
		);
	}

	#[test]
	fn test_find_best_power_region_any_size() {
		assert_eq!(find_best_power_region_any_size(18), (90, 269, 16, 113));
		assert_eq!(find_best_power_region_any_size(42), (232, 251, 12, 119));
	}
}
