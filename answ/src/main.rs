use rand::{RngExt, rng};
use std::io::{self, Write};

fn main() {
    println!(
        "(1) pc guess your num
(2) you guess the num
(3) pc guess your num(binary search)"
    );
    print!(": ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("type a number!");
    let input = input.trim().parse::<i32>().expect("not a number!");

    match input {
        1 => {
            println!("first number? okay!");
            first_game();
        }
        2 => {
            println!("second number? okay!");
            second_game();
        }
        3 => {
            println!("third number? okay!");
            third_game();
        }
        _ => {
            println!("type a correct number!");
        }
    }
}

fn first_game() {
    print!("type a your number from 1 to 100: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("type a number!");
    let user_num = input.trim().parse::<i32>().expect("not a number!");

    if user_num < 1 || user_num > 100 {
        println!("type a correct number!");
        return;
    }

    let mut max = 101;
    let mut min = 0;
    let mut pc_num = rng().random_range(1..101);
    println!("first: {pc_num}");

    loop {
        match pc_num.cmp(&user_num) {
            std::cmp::Ordering::Less => {
                min = pc_num + 1;
                pc_num = rng().random_range(min..max);
                println!("smaller: {pc_num}");
            }
            std::cmp::Ordering::Greater => {
                max = pc_num + 1;
                pc_num = rng().random_range(min..max);
                println!("bigger: {pc_num}");
            }
            std::cmp::Ordering::Equal => {
                println!("your number is {pc_num}");
                return;
            }
        }
    }
}

fn second_game() {
    let pc_num = rng().random_range(1..101);

    loop {
        print!("type a your number: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("type a number!");
        let user_num = input.trim().parse::<i32>().expect("not a number!");

        match pc_num.cmp(&user_num) {
            std::cmp::Ordering::Less => println!("pc number is smaller!"),
            std::cmp::Ordering::Greater => println!("pc number is bigger!"),
            std::cmp::Ordering::Equal => {
                println!("YOU WIN!");
                return;
            }
        }
    }
}

fn third_game() {
    print!("type a your number from 1 to 100: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("type a number!");
    let user_num = input.trim().parse::<i32>().expect("not a number!");

    if user_num < 1 || user_num > 100 {
        println!("type a correct number!");
        return;
    }

    let mut max = 101;
    let mut min = 1;
    let mut pc_num = (min + max) / 2;
    println!("first: {pc_num}");

    loop {
        match pc_num.cmp(&user_num) {
            std::cmp::Ordering::Less => {
                min = pc_num;
                pc_num = (max + min) / 2;
                println!("less: {pc_num}");
            }
            std::cmp::Ordering::Greater => {
                max = pc_num;
                pc_num = (max + min) / 2;
                println!("greater: {pc_num}");
            }
            std::cmp::Ordering::Equal => {
                println!("your number is {pc_num}");
                return;
            }
        }
    }
}
