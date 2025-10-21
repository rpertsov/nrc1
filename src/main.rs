use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 3 {
        let a = args[1].parse::<i32>();
        let b = args[2].parse::<i32>();
        match (a, b) {
            (Ok(a), Ok(b)) => {
                let sum = nrc1::add(a, b);
                println!("Sum {} + {} = {}", a, b, sum);
            }
            _ => {
                eprintln!("Mistake: arguments must be numeral.");
            }
        }
    } else {
        println!("Example: cargo run -- 2 3");
        let result = nrc1::add(2, 3);
        println!("2 + 3 = {}", result);
    }
}
