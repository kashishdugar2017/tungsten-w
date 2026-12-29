# tungsten.w

<img src="tungsten-vscode/screw.png" alt="A tungsten screw with a K cut into its head" width="160">

**All of Rust, plus promises that anyone can read.**

A promise is one line that starts with `ensures`. If it's broken, tungsten.w tells you, and on which line.

```text
let score = 12;
ensures score < 10
if score > 5 {
    println!("Great score!");
}
```

This prints:

```text
Promise broken: line 2: ensures score < 10
Great score!
```

## Learn it

**[Read the tungsten.w book](book/contents.md)**. It starts from zero: Chapter 0 shows you how to download everything.

## Try it

You need [Rust](https://www.rust-lang.org/tools/install). It works on Windows and Linux.

1. Download this repository: click the green **Code** button, then **Download ZIP**, and unzip it.
2. Open a terminal in the folder.
3. Type `cargo run`. That runs `main.w`.
4. Make your own file, like `hello.w`, and type `cargo run hello.w`.

## The words

Two words make a promise:

| Word | If it's broken |
|---|---|
| `ensures` | it tells you, and carries on |
| `demands` | it tells you, and stops the program |

And 25 words ask the question:

| Word | Example |
|---|---|
| `has` | `ensures "snowman" has "snow"` |
| `not has` | `ensures "snowman" not has "sun"` |
| `starts with` | `ensures "snowman" starts with "snow"` |
| `ends with` | `ensures "snowman" ends with "man"` |
| `not starts with` | `ensures "snowman" not starts with "sun"` |
| `not ends with` | `ensures "snowman" not ends with "ball"` |
| `is in` | `ensures "fly" is in strokes` |
| `not` | `ensures "red" not "green"` |
| `is empty` | `ensures "" is empty` |
| `is not empty` | `ensures "swim" is not empty` |
| `longer than` | `ensures "butterfly" longer than 8` |
| `exactly` | `ensures "teddy" exactly 5` (5 letters long) |
| `shorter than` | `ensures "fly" shorter than 8` |
| `even` | `ensures 8 even` |
| `odd` | `ensures 7 odd` |
| `multiple of` | `ensures 100 multiple of 25` |
| `positive` | `ensures 3 positive` |
| `negative` | `ensures -3 negative` |
| `between` | `ensures 10 between 5 20` (5 and 20 are out) |
| `at least` | `ensures 7 at least 7` (7 is in) |
| `at most` | `ensures 7 at most 7` (7 is in) |
| `same as` | `ensures "Rust" same as "Rust"` |
| `sorted` | `ensures [28, 30, 31] sorted` |
| `capital` | `ensures "Tara" capital` (starts with a big letter) |
| `and` | `ensures 7 odd and 7 at least 5` (both must be true) |

Signs from Rust, like `==`, `<` and `>`, work too.

## Your own language

You don't speak English? Teach tungsten.w your own words! Put this at the top of your file. Here it is in Hindi:

```tungsten
word वादा means ensures
word माँग means demands
word सम means even

वादा 8 सम
माँग 3 at least 1
```

It works with any language, and even with words that you make up.

## How it works

tungsten.w is a translator:

1. It reads your `.w` file.
2. Normal lines stay the same. Promises turn into real Rust.
3. It asks Rust to compile it and run it.

## Colours in VS Code

The `tungsten-vscode` folder gives `.w` files their colours and their screw.

1. Press **Ctrl + Shift + P**.
2. Choose **Developer: Install Extension from Location...**
3. Pick the `tungsten-vscode` folder, and then reload the window.

## It's very new

tungsten.w was born in December 2026, so it can't do everything yet. The list of what comes next is in [TODO.md](TODO.md). Found a bug, or have an idea? Open an issue!

## Not the only Tungsten

There are other projects called Tungsten. This one is **tungsten.w**, with the K screw.
