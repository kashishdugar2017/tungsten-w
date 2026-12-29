# Chapter 4: Ownership: the water bottle

In this chapter you will make a water bottle. You will let a friend look at it, let a friend paint it, and then sell it!

## Who owns it?

In Rust, everything has **one** owner. Look at this bottle:

```rust
let mut bottle = String::from("water");
```

The variable `bottle` owns the water. When the owner is finished, Rust cleans up by itself, so nothing is left lying around.

Ownership is like a water bottle. Let's explore its features!

## Scope: how long does it live?

A **scope** is everything between a `{` and its `}`. If you make something inside a scope, it only lives there. After the `}`, it's gone!

```rust
{
    let cap = String::from("blue");
}
println!("{}", cap);
```

If you print `cap` after the `}`, Rust says it can't find it. The cap was only there inside the `{ }`.

## Borrowing: `&` and `&mut`

You don't have to give your bottle away to share it. You can lend it! That's called **borrowing**.

- `&` means "you can look, but it's still mine".
- `&mut` means "you can change it, but it's still mine".

```rust
let borrower = &bottle;
let painter = &mut bottle;
painter.push_str("stars");
```

Lots of friends can look at the same time. But only **one** can paint, and nobody can look while they paint. If two people painted at once, it would be a mess!

Now make a promise with `has`: after painting, the bottle has "stars".

## Selling it: a move

If you give the bottle away with no `&`, you sold it! Now somebody else owns it. That's called a **move**.

You make a variable called `buyer`, and you give it `bottle`. From now on, `buyer` owns the water, and `bottle` is empty-handed.

## The whole program

```rust
let mut bottle = String::from("water");

let borrower = &bottle;
println!("{}", borrower);

let painter = &mut bottle;
painter.push_str(" stars");
println!("{}", painter);
ensures painter has " stars"

let buyer = bottle;
```

## Break it!

Print `bottle` **after** you sold it, and run it again.

<details>
<summary><b>What happens?</b> (guess first, then click)</summary>

You get an error like this:

```text
error[E0382]: borrow of moved value: `bottle`
```

You can't drink from a bottle that you sold!

</details>

## Your turn

Build a similar program but with your own example.

[Next: Chapter 5: Structs: a blank form](05-structs.md) | [Back to the contents](contents.md)
