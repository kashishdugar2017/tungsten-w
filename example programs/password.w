use std::io;

    let password = String::from("teddyhasnohead7");
    let mut tries = 0;

    ensures password longer than 8
    ensures password not starts with "123"

    loop {
        if tries == 3 {
            println!("Locked🔒");
            break;
        }

        println!("What is the password");
        let mut guess = String::new();
            io::stdin()
                .read_line(&mut guess)
                .expect("OOPS! Failed to read line");
            let guess = guess.trim();

        if guess == password {
            println!("Enter!🎯");
            break;
        }
        else {
            println!("Try again🔄️");
            tries += 1;
        }
    }



