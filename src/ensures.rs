fn ensures(promise: bool, name: &str) {
    if promise == true {
    } else {
        println!("Promise broken: {}", name)
    }
}
