#[allow(dead_code)]
fn ensures(promise: bool, name: &str) {
    if promise == true {
    } else {
        println!("Promise broken: {}", name);
    }
}

#[allow(dead_code)]
fn demands(promise: bool, name: &str) {
    if promise == true {
    } else {
        println!("Promise broken: {}", name);
        std::process::exit(1);
    }
}

