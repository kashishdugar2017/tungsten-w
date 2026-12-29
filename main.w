let score = 12;

if score > 5 {
    ensures score < 10
}
demands score < 10
println!("The robot arm moves!");