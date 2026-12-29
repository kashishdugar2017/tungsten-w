# Chapter 6: Enums and match: which door?

In this chapter you stand in front of three doors. Behind one is a pool, behind one is a cake, and behind one is a monster!

## What is an enum?

A struct has a shirt box **and** a sun cream box. You fill in all of them. But a door is different: it's the pool **or** the cake **or** the monster. It can only be one!

For that, Rust has the **enum**. It's a list of everything that something can be.

```rust
enum Door {
    Pool,
    Cake,
    Monster,
}
```

To choose one, you write the enum's name, two colons, and the one you want. So the cake door is `Door::Cake`.

An enum is like a group of girls who could be part of a relay team(only 1 swimmer swimming at a time); It is a value that can be one of a group

## Which door? `match`

Now you want to do something different for every door. `match` looks at the door, and goes down the list until it finds the right one.

Every line in a `match` has three parts: which door, an arrow `=>`, and what to do.

```rust
match door {
    Door::Pool => println!("Splash!, Splish!"),
    Door::Cake => {
        println!("Yum!");
        cakes += 1;
    }
    Door::Monster => println!("Run!"),
}
```

`match` is very careful. If you forget a door, Rust won't run your program!

## A promise!

You go through all three doors, one after another. At the end you must have found exactly one cake, so you can promise that `cakes` is at least 1 and at most 1.

## The whole program

```rust
enum Door {
    Pool,
    Cake,
    Monster,
}

let mut cakes = 0;
for door in [Door::Pool, Door::Cake, Door::Monster] {
    match door {
        Door::Pool => println!("Splash!, Splish!"),
        Door::Cake => {
            println!("Yum!");
            cakes += 1;
        }
        Door::Monster => println!("Run!"),
    }
}
ensures cakes at least 1
ensures cakes at most 1
```

## Break it!

Take out the monster line from the `match`, and run it again.

<details>
<summary><b>What happens?</b> (guess first, then click)</summary>

You get an error like this:

```text
error[E0004]: non-exhaustive patterns: `Door::Monster` not covered
```

"Non-exhaustive" means that you didn't think of everything. Rust saw the monster, and you forgot it!

</details>

## Your turn

1. Add a fourth door. What's behind it? (Rust will complain till you add it to the match!)
2. Put two cakes in the list. Which promise breaks?
3. Make the monster eat a cake: cakes goes down by 1. 
4. Make your own enum: ice cream flavours, swimming strokes, or moods of a sibling. 

[Next: Chapter 7: Many rooms: packages, crates and modules](07-modules.md) | [Back to the contents](contents.md)
