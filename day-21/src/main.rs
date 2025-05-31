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
        // attempt_target = 10373714;
        attempt_target = 4332021;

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

// old instruction program
/*
#ip 2
seti 123 0 3
bani 3 456 3
eqri 3 72 3
addr 3 2 2
seti 0 0 2
seti 0 5 3
bori 3 65536 1
seti 10373714 2 3
bani 1 255 5
addr 3 5 3
bani 3 16777215 3
muli 3 65899 3
bani 3 16777215 3
gtir 256 1 5
addr 5 2 2
addi 2 1 2
seti 27 7 2
seti 0 3 5
addi 5 1 4
muli 4 256 4
gtrr 4 1 4
addr 4 2 2
addi 2 1 2
seti 25 4 2
addi 5 1 5
seti 17 0 2
setr 5 2 1
seti 7 4 2
eqrr 3 0 5
addr 5 2 2
seti 5 7 2
*/
