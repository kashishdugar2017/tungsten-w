# Chapter 1: Hello, world!

## What is a program?

A program is something we use to tell a computer what to do.

## Your first program

Make a new file called `hello.w`, and type this:

```rust
println!("Hello, world!");
```

Then open a terminal in the `tungsten-w` folder, and type:

```text
cargo run hello.w
```

You will see:

```text
Hello, world!
```

## What does it mean?

- `println!` tells the computer to show something on the screen.
- The words between the `" "` are what it shows.
- The `;` at the end means this line is finished.

`println!` is like a printer but in the terminal.

## Break it!

Breaking code on purpose is a good way to learn. Take out the last `"` and run it again.

<details>
<summary><b>What happens?</b> (guess first, then click)</summary>

You get an error, and then this:

```text
That's not tungsten
```

That's okay! Put the `"` back, and it works again.

</details>

## Your turn

Make a program print a self-intro.

[Next: Chapter 2: A swim game](02-swim-game.md) | [Back to the contents](contents.md)
