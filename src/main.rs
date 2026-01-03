use std::io;
use rand::Rng;
use std::cmp::Ordering;


// fn main() {
//     println!("Guess number");
//     let secret_number = rand::rng().random_range(1..=100);
    
//     println!("Guess a number between 1 and 100");

//     loop {

//* */         let mut guess = String::new();

//         io::stdin().read_line(&mut guess).expect("failed to read input");
//* */         let guess: i32 = guess.trim().parse().expect("falied to parse");  This concept is called shaddowing 

//         println!("You guessed {}", guess);


//         if guess < secret_number {
//             println!("number is smaller than the actual.");
//             print!("Guess again: ");
            
//         } else if guess > secret_number {
//             println!("number is greater than the actual.");
//             print!("Guess again: ");
//         } else {
//         println!("you won");
//             break;
//         }
//     }
// }

fn main() {
    println!("Guess number");
    let secret_number = rand::rng().random_range(1..=100);
    
    println!("Guess a number between 1 and 100");

    loop{
        let mut guess = String::new();

        io::stdin().read_line(&mut guess).expect("failed to read input");
        let guess: i32 = match guess.trim().parse(){
            Ok(num)=> num,
            Err(_)=> {
                println!("please enter a valid number!");
                continue;
            }
        };

        println!("You guessed {}", guess);

        match guess.cmp(&secret_number) {
            Ordering::Equal => {
                println!("You won");
                break;
            },
            Ordering::Less => println!("Number is smaller!"),
            Ordering::Greater => println!("number is greater!")
        }
    }
}