use std::io;

let strokes = ["breast", "free", "back", "fly"];
let secret = strokes[0];

loop {
    println!("Guess the secret stroke(choose from: breast, free, back, fly)");

    let mut guess = String::new();
    io::stdin()
        .read_line(&mut guess)
        .expect("OOPS! Failed to read line");
    let guess = guess.trim();

    ensures strokes.contains(&guess)

    if guess == secret {
        println!("Yay, You won");
        break;
    }
    else {
        println!("Nope");
    }
}
