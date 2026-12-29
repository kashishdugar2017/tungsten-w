# Chapter 12: When it must stop: `demands`

In this chapter everybody wants to jump into the pool, but somebody forgot the water!

## Some promises are too important

If a promise with `ensures` is broken, the program tells you and carries on. That's fine for snacks. But what if there's no water in the pool? Then nobody may jump, and the program must stop **now**.

For that, you have `demands`.

```text
demands water positive
```

If it's true, nothing happens. If it's broken, tungsten.w tells you, and stops the program at once. Nothing after that line runs.

`demands` is like if i need to cleanup give me something messy

## Which one do I use?

Ask yourself: "If this is broken, is it dangerous or silly to go on?"

| What's wrong? | Use |
|---|---|
| Not many snacks | `ensures` |
| No water in the pool | `demands` |
| The music is too loud | `ensures` |
| No list to look at | `demands` |

`demands` uses the same 25 words as `ensures`.

## Where do I put it?

Put `demands` **before** the dangerous part. If you check the water after everybody has jumped, it's too late!

## The whole program

```rust
let water = 0;
let snacks = 2;
println!("I am at the pool");
ensures snacks at least 3
println!("never mind");
demands water positive
println!("Everybody jumps in!");
```

When you run it, both promises are broken. But look: the last line never gets printed. Nobody jumps!

## Break it!

Pour some water in: change `water` to 500. Then run it again.

<details>
<summary><b>What happens?</b> (guess first, then click)</summary>

Now only the snacks are broken, and the last line gets printed. Splash! You didn't break it at all, you mended it.

</details>

## Your turn

1. Make a program that asks you to check that a list is not empty but demand it to make sure a list exists

[Next: Chapter 13: The lazy packer: how to write a good promise](13-lazy-packer.md) | [Back to the contents](contents.md)
