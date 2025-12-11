#[derive(Debug)]
enum Direction {
    R(i32),
    L(i32),
}

fn main() {
    let input = std::fs::read_to_string("src/data.txt").unwrap();

    let result: Vec<Direction> = input
        .lines()
        .map(|x| {
            let first = x.chars().next().unwrap();
            let rest = &x[1..];
            let num = rest.parse().unwrap();
            match first {
                'L' => Direction::L(num),
                'R' => Direction::R(num),
                _ => {
                    println!("error parsing data.txt");
                    std::process::exit(1);
                }
            }
        })
        .collect();
    println!("finish parsing data");

    // PART 1
    // let mut dial: i32 = 50;
    //
    // println!("{:?}", calculate(&mut dial, result));

    // PART 2
    let mut dial = 50;
    println!("{:?}", calculate_part2(&mut dial, result))
}

fn calculate(dial: &mut i32, result: Vec<Direction>) -> i32 {
    let mut counter = 0;
    for i in result {
        match i {
            Direction::L(x) => rotate_to_left(dial, x),
            Direction::R(x) => rotate_to_right(dial, x),
        }

        if *dial == 0 {
            counter += 1;
        }
    }
    counter
}

fn calculate_part2(dial: &mut i32, result: Vec<Direction>) -> i32 {
    let mut counter = 0;
    for i in result {
        let mut c = 0;
        match i {
            Direction::L(x) => c = rotate_to_left_p2(dial, x),
            Direction::R(x) => c = rotate_to_right_p2(dial, x),
        }

        counter += c;
    }
    counter
}
fn rotate_to_right_p2(dial: &mut i32, x: i32) -> i32 {
    let mut count = (x as f32 / 100.0).floor() as i32;
    let prev_dial = *dial;
    if count == 0 {
        if prev_dial + x > 99 {
            count += 1;
        }
    } else {
        if prev_dial + x.rem_euclid(100) > 99 {
            count += 1;
        }
    }
    *dial = (*dial + x).rem_euclid(100);
    count
}

fn rotate_to_left_p2(dial: &mut i32, x: i32) -> i32 {
    let mut count = (x as f32 / 100.0).floor() as i32;
    let prev_dial = *dial;
    if count == 0 {
        if prev_dial > 0 {
            if prev_dial - x <= 0 {
                count += 1;
            }
        }
    } else {
        if prev_dial > 0 {
            if prev_dial - x.rem_euclid(100) <= 0 {
                count += 1;
            }
        }
    }
    *dial = (*dial - x).rem_euclid(100);
    count
}

fn rotate_to_right(dial: &mut i32, x: i32) {
    *dial = (*dial + x) % 100;
}

fn rotate_to_left(dial: &mut i32, x: i32) {
    *dial = (*dial - x) % 100;
}
