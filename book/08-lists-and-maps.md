# Chapter 8: Lists and maps: the swimsuit drawer and valet parking

In this chapter you get a drawer for your swimsuits, and somebody who parks your car!

## A list: the swimsuit drawer

An array can never grow. But you buy new swimsuits, so your drawer must grow, too! For that, Rust has the **vector**. You make one with `vec!`, and you put a new thing at the end with `push`.

```rust
let mut drawer = vec!["blue", "stripy"];
drawer.push("racing");
```

A vector is like a desk you can add a new notebook

## Looking at everything

A `for` loop takes every swimsuit out, one after another. The `&` means that you only borrow the drawer, so you still have it afterwards. (Remember the water bottle in Chapter 4?)

```rust
for suit in &drawer {
    println!("I have a {} swimsuit!", suit);
}
```

## Words that grow: `String`

There are two kinds of words in Rust.

- `"blue"` is like the words printed on a T-shirt. They never change. Rust calls this a `&str`.
- A **String** is like words on a whiteboard. You can always write more! You make one with `String::from`.

Your drawer needs a label. So write one, and then add to it with `push_str`:

```rust
let mut label = String::from("My swim");
label.push_str("suits");
println!("{}", label);
```

This prints `My swimsuits`. It's just like the drawer: it needs `mut`, because it grows.

## A map: valet parking

At a big hotel, somebody parks your car for you and gives you a ticket with a number. Later you show your ticket, and you get **your** car back. You don't have to look at all the other cars!

Rust calls this a **hash map**. The ticket is the **key**, and the car is the **value**. It isn't always there, so you have to ask for it at the top of your file:

```rust
use std::collections::HashMap;
```

Then you make an empty car park, and you `insert` two cars. First comes the ticket, and then the car.

```rust
let mut parking = HashMap::new();
parking.insert(7, "red car");
parking.insert(12, "big truck");
```

## Getting your car back

You show your ticket with `get`. But what if nobody has ever parked a car with that number? So `get` gives you one of two things: `Some`, with your car inside, or `None`. That's an enum, like the doors in Chapter 6, so you can use `match`!

```rust
match parking.get(&7) {
    Some(car) => println!("{}",car),
    None => println!("Car is missing"),
}
```

## A promise!

There are 3 swimsuits in the drawer now, and one of them is the racing one. So you can promise that the drawer is exactly 3 long, that `"racing"` is in it, and that it is not empty. You can promise something about the label, too: it ends with `"suits"`.

## The whole program

```rust
use std::collections::HashMap;

let mut drawer = vec!["blue", "stripy"];
drawer.push("racing");
for suit in &drawer {
    println!("I have a {} swimsuit!", suit);
}

let mut label = String::from("My swim");
label.push_str("suits");
println!("{}", label);

let mut parking = HashMap::new();
parking.insert(7, "red car");
parking.insert(12, "big truck");

match parking.get(&7) {
    Some(car) => println!("{}",car),
    None => println!("Car is missing"),
}

ensures drawer exactly 3
ensures "racing" is in drawer
ensures drawer is not empty
ensures label ends with "suits"
```

## Break it!

Ask for a swimsuit that isn't there. Add this line at the end, and run it again.

```rust
println!("{}", drawer[10]);
```

<details>
<summary><b>What happens?</b> (guess first, then click)</summary>

The program starts, and then it stops with a message like this:

```text
index out of bounds: the len is 3 but the index is 10
```

There are only 3 swimsuits, so there is no number 10. And Rust starts counting at 0, so even `drawer[3]` doesn't work!

</details>

## Your turn

1. Make a map of your own: a friend's name, and their favourite ice cream. 

[Next: Chapter 9: When things go wrong: errors](09-errors.md) | [Back to the contents](contents.md)
