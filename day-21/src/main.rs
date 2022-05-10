fn simulate() {
    const TARGET: i64 = 0;
    let mut numbers = Vec::new();
    let mut attempt_target = -1;

    while attempt_target != TARGET {
        if attempt_target > 0 {
            if numbers.contains(&attempt_target) {
                println!("generated numbers in order: {:?}", numbers);
                println!("lowest non negative integer value for register 0 causing the program to halt the most quickely: \x1b[34m{}\x1b[0m", numbers[0]);
                println!("largest non negative integer value for register 0 causing the program to halt: \x1b[34m{}\x1b[0m", numbers.last().unwrap());
                return
            }
            numbers.push(attempt_target);
        } else {
            attempt_target = 0;
        }

        let mut r1 = attempt_target | 0x10000;
        attempt_target = 10373714;

        loop {
            let mut r5 = r1 & 0xFF;
            attempt_target += r5;
            attempt_target &= 0xFFFFFF;
            attempt_target *= 65899;
            attempt_target &= 0xFFFFFF;
            if r1 < 256 {
                break
            }

            r5 = 0;
            while (r5 + 1) * 256 <= r1 {
                r5 += 1;
            }
            r1 = r5;
        }
    }
}

fn main() {
    simulate();
}
