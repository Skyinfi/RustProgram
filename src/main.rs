use rand::Rng;
use std::cmp::Ordering;
use std::io;
fn main() {
    println!("Guess the number!");
    let secret_number = rand::thread_rng().gen_range(1..=100);
    println!("The secret number is {secret_number}");

    // 对手的猜测范围
    let mut opponent_min: u32 = 1;
    let mut opponent_max: u32 = 100;

    loop {
        // 玩家猜测
        println!("Please input your guess");
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Fail to read line");

        let guess: u32 = guess.trim().parse().expect("Please type a number");
        println!("You guessed: {guess}");

        // 对手智能猜测（在当前范围内）
        let opponent_guess = rand::thread_rng().gen_range(opponent_min..=opponent_max);
        println!("Opponent guessed: {opponent_guess} (range: {opponent_min}-{opponent_max})");

        // 判断胜负
        let player_wins = guess == secret_number;
        let opponent_wins = opponent_guess == secret_number;

        if player_wins && opponent_wins {
            println!("It's a tie! Both guessed correctly!");
            break;
        } else if player_wins {
            println!("You win!");
            break;
        } else if opponent_wins {
            println!("Opponent wins!");
            break;
        } else {
            // 显示提示信息
            match guess.cmp(&secret_number) {
                Ordering::Less => println!("Your guess is too small"),
                Ordering::Greater => println!("Your guess is too big"),
                Ordering::Equal => {}
            }
            match opponent_guess.cmp(&secret_number) {
                Ordering::Less => {
                    println!("Opponent's guess is too small");
                    opponent_min = opponent_guess + 1;
                }
                Ordering::Greater => {
                    println!("Opponent's guess is too big");
                    opponent_max = opponent_guess - 1;
                }
                Ordering::Equal => {}
            }
            println!();
        }
    }
}
