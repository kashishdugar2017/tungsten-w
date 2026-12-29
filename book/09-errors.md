# Chapter 9: When things go wrong: errors

In this chapter somebody types "banana" instead of a swimming time, and your program doesn't cry.

## Two kinds of trouble

Sometimes a problem is so bad that you must stop at once. If there is no water in the pool, nobody swims! In Rust, that's a **panic**. The program prints a message and stops.

```rust
panic!("There's no water in the pool!");
```

But most problems are small. If your goggles leak, you don't cancel the race. You fix them, and carry on.

tungsten.w has the same two kinds: `demands` stops the program, and `ensures` tells you and carries on!

## `Result`: it worked, or it didn't

A time from the keyboard is a word, like `"30"`. To do maths with it, you turn it into a number with `parse`. But what if the word is `"banana"`?

So `parse` doesn't give you a number. It gives you a **Result**, and that's an enum with two doors:

- `Ok`, with the number inside
- `Err`, with the problem inside

A `Result` is like a parcel `Ok` is like a present `Err` is like an empty parcel

## Passing the problem on: `?`

This function adds up the two halves of your race. The `?` is very lazy. If it gets an `Ok`, it takes the number out. If it gets an `Err`, it stops the function and hands the problem to somebody else!

```rust
fn total(first: &str, second: &str) -> Result<i32, std::num::ParseIntError> {
    let first: i32 = first.parse()?;
    let second: i32 = second.parse()?;
    Ok(first + second)
}
```

The long name at the end, `std::num::ParseIntError`, is just the kind of problem: a word that wouldn't turn into a number.

## Opening the doors

Now somebody has to look at the `Result`. That's you, with `match`!

```rust
match total("30", "32") {
    Ok(seconds) => println!("{}", seconds),
    Err(problem) => println!("seconds not found: {}", problem),
}
```

Then do the same with `"30"` and `"banana"`.

## A promise!

30 and 32 make 62. So you can promise that the answer is `Ok(62)`:

```rust
ensures total("30", "32") == Ok(62)
```

## The whole program

```rust
fn total(first: &str, second: &str) -> Result<i32, std::num::ParseIntError> {
    let first: i32 = first.parse()?;
    let second: i32 = second.parse()?;
    Ok(first + second)
}

match total("30", "32") {
    Ok(seconds) => println!("{}", seconds),
    Err(problem) => println!("seconds not found: {}", problem),
}

match total("30", "banana") {
    Ok(seconds) => println!("{}", seconds),
    Err(problem) => println!("seconds not found: {}", problem),
}

ensures total("30", "32") == Ok(62)
```

## Break it!

Sometimes you're too lazy for a `match`. Then you can use `expect`: it takes the number out, and if there isn't one, it panics. Add this line at the end, and run it again.

```rust
let time: i32 = "banana".parse().expect("That's not a time!");
```

<details>
<summary><b>What happens?</b> (guess first, then click)</summary>

The program does everything else first, and then it stops with a message like this:

```text
That's not a time!: ParseIntError { kind: InvalidDigit }
```

"Invalid digit" means that b isn't a number. Your own words come first, so write something helpful!

</details>

## Your turn

1. Make a similar program
2. Break It

[Next: Chapter 10: Generics, traits and lifetimes](10-generics-traits-lifetimes.md) | [Back to the contents](contents.md)
