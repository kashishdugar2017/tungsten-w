# Chapter 2: A swim game

In this chapter you will make a real game! The computer has a secret swimming stroke, and you have to guess it.

## How the game works

1. The game asks you to guess the stroke.
2. If you are wrong, it only says "Nope", and you try again.
3. If you are right, you get a "Yay!", and the game ends.

## Step 1: The list and the secret

There are 4 strokes: freestyle, backstroke, breaststroke and butterfly. First we put them in a **list**, and then we choose the secret one.

```rust
use std::io;

let strokes = ["breast", "free", "back", "fly"];
let secret = strokes[0];
```

A list is like a shopping list.

## Step 2: Ask again and again

A `loop` does the same thing again and again, until you tell it to `break`.

```rust
loop {
    println!("Guess the secret stroke(choose from: breast, free, back, fly)");
```

A `loop` is like a swimmer who keeps swimming; `break` is like the coach shouting STOP!

## Step 3: Read the guess

Now the game has to listen to what you type.

```rust
let mut guess = String::new();
    io::stdin()
        .read_line(&mut guess)
        .expect("OOPS! Failed to read line");
let guess = guess.trim();
```

## Step 4: A promise!

What if somebody guesses `banana`? That's not a stroke! So we make a promise: the guess is in the list.

```rust
ensures strokes.contains(&guess)
```

If the promise is broken, tungsten.w tells you, and the game goes on.

## Step 5: Right or wrong?

An `if` checks something. If it's true, it does the first part. If not, it does the `else` part.

```rust
 if guess == secret {
        println!("Yay, You won");
        break;
    }
    else {
        println!("Nope");
    }
```

## The whole game

```rust
use std::io;

let strokes = ["breast", "free", "back", "fly"];
let secret = strokes[0];

loop {
    println!("Guess the secret stroke(choose from: breast, free, back, fly)");

    let mut guess = String::new();
    io::stdin()
        .read_line(&mut guess)
        .expect("OOPS! Failed to read line");
    let guess = guess.trim();

    ensures strokes.contains(&guess)

    if guess == secret {
        println!("Yay, You won");
        break;
    }
    else {
        println!("Nope");
    }
}
```

<details>
<summary><b>If you guess banana, how many lines does the game say back?</b> (guess first, then click)</summary>

Two! First the broken promise, and then "Nope".

</details>

## Your turn

Add a section that asks for a guess on how many laps are done.

[Next: Chapter 3: Variables, functions and loops](03-variables-functions-loops.md) | [Back to the contents](contents.md)
