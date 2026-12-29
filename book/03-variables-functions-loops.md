# Chapter 3: Variables, functions and loops

In this chapter you will make a lap counter for a swimmer. You need three things: something to remember the laps, something to work out the metres, and something to do it again and again.

## Variables

A variable remembers something for you. You make one with `let`, and you give it a name.

```rust
let pool = 25;
```

A variable is like a name for something.

## Can it change?

A variable can't change, unless you say so. If you want it to change, you write `mut` after `let`.

```rust
let mut laps = 0;
```

The pool never gets longer, so `pool` doesn't need `mut`. But the swimmer keeps swimming, so `laps` does!

## Functions

A function is a small machine. You put something in, and something comes out.

This one is called `meters`. You put in the laps, and out come the metres.

```rust
fn meters(laps: i32, pool: i32) -> i32 {
    laps * pool
}
```

A function is like a washing machine: dirty clothes go in, clean ones come out.

## Loops

In Chapter 2 you used `loop`, which goes on until you say `break`. If you already know how many times, use `for`.

```rust
for _lap in laps ..4 {
    laps += 1;
    println!("{} meters", meters(laps, pool));
}
```

## A countdown with `while`

A `while` loop goes on for as long as something is true. Before the swimmer dives in, we count down: 3, 2, 1, GO!

```rust
let mut count = 3;
while count > 0 {
    println!("{}", count);
    count -= 1
}
println!("GO");
```

A `while` loop is like telling somebody to do something until we say STOP!

## A promise!

The swimmer only swims 4 laps, so there can never be more than 4. Put a promise inside the loop:

```rust
ensures laps between 0 5
```

## The whole program

Here is everything together. Don't write `fn main`: tungsten.w does it for you!

```rust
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
```

## Break it!

Take out the word `mut` in front of `laps`, and run it again.

<details>
<summary><b>What happens?</b> (guess first, then click)</summary>

You get an error like this:

```text
error[E0384]: cannot assign twice to immutable variable `laps`
help: consider making this binding mutable
```

"Immutable" means it can't change. Rust even tells you how to fix it: put the `mut` back!

</details>

## Your turn

Make it ask for your name before starting, and print your name every time you finish a lap.

[Next: Chapter 4: Ownership: the water bottle](04-ownership.md) | [Back to the contents](contents.md)
