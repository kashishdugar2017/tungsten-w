# tungsten.w

<img src="tungsten-vscode/screw.png" alt="A tungsten screw with a K cut into its head" width="160">

**All of Rust, plus promises that anyone can read.**

A promise is one line that starts with `ensures`. If it's broken, tungsten.w tells you.

```text
let score = 12;
ensures score < 10
if score > 5 {
    println!("Great score!");
}
```

This prints:

```text
Promise broken: ensures score < 10
Great score!
```

## Try it

Right now it works on Windows, and you need [Rust](https://www.rust-lang.org/tools/install).

1. Download this repository: click the green **Code** button, then **Download ZIP**, and unzip it. (Or use `git clone`.)
2. Open a terminal in the folder.
3. Type `cargo run`.
4. Now change `first.w`, and run it again!

## How it works

tungsten.w is a translator:

1. It reads `first.w`.
2. Normal lines stay the same. Lines that start with `ensures` turn into real Rust.
3. It writes `out.rs`, and asks Rust to compile it and run it.

## Colours in VS Code

The `tungsten-vscode` folder gives `.w` files their colours and their screw.

1. Press **Ctrl + Shift + P**.
2. Choose **Developer: Install Extension from Location...**
3. Pick the `tungsten-vscode` folder, and then reload the window.

## It's very new

tungsten.w was born in December 2026, so it can't do everything yet:

- Promises only work at the very start of a line, so not inside an `if` yet.
- It always reads `first.w`.
- It doesn't tell you the line number yet.

The list of what comes next is in [TODO.md](TODO.md). Found a bug, or have an idea? Open an issue!

## Not the only Tungsten

There are other projects called Tungsten. This one is **tungsten.w**, with the K screw.
