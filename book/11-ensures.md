# Chapter 11: Your first promise: `ensures`

In this chapter you plan a party, and your program catches you when there isn't enough cake!

## What is a promise?

A promise is one line that must be true. You start it with `ensures`.

```text
ensures cakes at least guests
```

If it's true, nothing happens. No news is good news! If it's **not** true, tungsten.w tells you, and on which line. Then the program carries on.

A promise is like a promise the ones you say i promise i will cleanup.

## Why not just look?

You could look at your program and say "that's fine!". But next week you change one line, and forget the rest. A promise never forgets. It looks every single time you run it.

## The words

Every promise has a **word** in the middle, or at the end. Here are all 25 of them, and all these promises are true:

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

And if you know Rust's signs, like `==`, `<` and `>`, they work, too.

## Your own words

You can teach tungsten.w your own language! Write `word`, then your word, then `means`, and then the word that tungsten.w knows. Here it is in Hindi:

```tungsten
word वादा means ensures
word माँग means demands
word सम means even

वादा 8 सम
माँग 3 at least 1
```

वादा is "promise", माँग is "demand", and सम is "even". It works with French, Malayalam, or a language that only you and your best friend speak!

## Quotes

If it's a real word, put it in quotes. If it's a name from your program, don't!

```text
ensures hotel starts with "Sunny"
```

`hotel` is a name, and `"Sunny"` is a word.

## Brackets

If you do maths in a promise, put brackets around it:

```text
ensures (cakes + guests) odd
```

You'll see why in "Break it!".

## The whole program

```text
let cakes = 12;
let guests = 5;
let hotel = "Sunny Hotel";

println!("Let's plan the party!");
ensures cakes at least guests
ensures cakes multiple of guests
ensures (cakes + guests) odd
ensures hotel starts with "Sunny"
ensures hotel not has "monster"
println!("The party goes on!");
```

One promise is broken! 12 cakes and 5 guests: somebody gets less. But the program still goes on to the end.

## Break it!

Take the brackets away. Write a file with only this line:

```text
ensures 1 + 1 even
```

<details>
<summary><b>1 + 1 is 2, and 2 is even. So what happens?</b> (guess first, then click)</summary>

It says that the promise is broken!

```text
Promise broken: line 1: ensures 1 + 1 even
```

Without brackets, `even` only looks at the last 1, and not at the whole sum. With `(1 + 1) even`, it works.

</details>

## Your turn

1. Choose 10 words for each make promises one broken, and one working per word

[Next: Chapter 12: When it must stop: `demands`](12-demands.md) | [Back to the contents](contents.md)
