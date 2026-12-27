let pool = 25;
let mut laps = 0;

fn meters(laps: i32, pool: i32) -> i32 {
    laps * pool
}

let mut count = 3;
while count > 0 {
    println!("{}", count);
    count -= 1
}
println!("GO");

for _lap in laps ..4 {
    laps += 1;
    println!("{} meters", meters(laps, pool));
    ensures laps between 0 5
}