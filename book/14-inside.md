# Chapter 14: How tungsten.w works inside

In this chapter you open up tungsten.w and look at the wheels. It's only about 160 lines long, and you've already learned everything you need to read it!

## It's a translator

Your computer doesn't understand tungsten.w. It doesn't understand Rust, either! But there's a program called `rustc` that turns Rust into something the computer can run. So tungsten.w only has to do one thing: turn your `.w` file into Rust.

tungsten.w is like Rattle but usable to humans on any device

## Line by line

It reads your file one line at a time. If a line doesn't start with `ensures` or `demands`, it's already Rust, so it stays the same. If it's a promise, it gets translated:

```text
ensures snacks at least 3
```

turns into

```rust
ensures(snacks >= 3, "line 5: ensures snacks at least 3");
```

`ensures` is a small function. It gets two things: the question, and what to say if the answer is no.

## Finding the word

A function called `meaning` looks for your word and swaps it for Rust. For `at least`, it does this:

```rust
if let Some ((left, right)) = cut(question, " at least ") {
    return format!("{} >= {}", left, right);
}
```

It cuts the promise in two, and puts `>=` in the middle. There's one of these for every word.

The long words come first! `not starts with` has `starts with` inside it, so if the short one came first, it would grab the wrong promise.

## Learning your words

First, tungsten.w reads the whole file and collects every `word ... means ...` line in a list. Then every line goes through two functions, like a relay: `swap` changes your words into tungsten.w's words, and `translate` changes those into Rust.

## Scissors that count

What about this one?

```text
ensures "she has it" starts with "she"
```

There's a `has` inside the quotes! If tungsten.w cut there, Rust would go crazy. So `cut` counts the quotes before the word. If the number is even, it's safe to cut. If it's odd, a sentence is still open.

## Tidying up

At the end, tungsten.w writes everything into a file called `out.rs`, asks `rustc` to build it, and runs it. Then it deletes the file again.

You don't see it, but secretly it makes sure it's unbreakable.

## Break it!

Look for a hole! Write a promise that tungsten.w doesn't know:

```text
ensures 5 bigger than 3
```

<details>
<summary><b>What happens?</b> (guess first, then click)</summary>

`meaning` can't find any of its words, so it gives the line to Rust just as it is. Rust doesn't know "bigger than" either, so you get an error, and at the end:

```text
That's not tungsten
```

</details>

## Your turn

1. Find a `main.rs` inside your `tungsten-w` folder and add one new word and tell me about it: open an issue on GitHub

[Next: Chapter 15: Your own language](15-your-own-language.md) | [Back to the contents](contents.md)
