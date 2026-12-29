# Chapter 13: The lazy packer: how to write a good promise

In this chapter you meet the lazy packer. He keeps every promise, and he still ruins your holiday!

## Two people

There are always two people. The **boss** writes the promises. The **lazy packer** must keep every one of them, but he wants to do as little as he can, or something silly. If he can cheat, it's not his fault. The promise was too weak!

## Pack my bag

The boss says: "Pack 1 laptop, 1 charger and 2 notebooks. Everything is clean and in perfect condition. The bag is next to the front door."

Every word is kept. So what went wrong?

<details>
<summary><b>The 2 notebooks were clean and perfect. How did he ruin them?</b> (guess first, then click)</summary>

They were already full of writing!

</details>

<details>
<summary><b>The bag was next to the front door. Where was it?</b> (guess first, then click)</summary>

On **top** of the front door. That's next to it, technically!

</details>

<details>
<summary><b>There was 1 laptop and 1 charger. What was wrong with them?</b> (guess first, then click)</summary>

It was a kid's toy laptop, and a phone charger.

</details>

## How to catch him

Here is what a good promise needs, so that no one can cheat:

1. **Where** is it?
2. **When** must it be ready?
3. **What** is it, exactly? Which one?
4. It is in **perfect** condition.
5. It is **my size**, and clean.
6. **The person chooses.**

And one little word beats nearly everything: **usable**.

The lazy packer is like a cheater

## The lazy packer in a program

He lives in programs, too! The boss wants the biggest number in a list. She promises only that the answer is at least as big as every number in the list. The lazy packer doesn't even look. He just says 100!

100 is bigger than 3, 8 and 5, so the promise is kept. But there's no 100 in the list. So the boss needs a second promise: the answer `is in` the list.

## The whole program

```text
let list = [3, 8, 5];
let answer = 100;

for place in 0..3 {
    ensures answer at least list[place]
}
ensures answer is in list
```

Now he's caught:

```text
Promise broken: line 7: ensures answer is in list
```

## Break it!

Be the lazy packer. Change `answer` to another number from the list, like 5.

<details>
<summary><b>5 is in the list. Can he get away with it?</b> (guess first, then click)</summary>

No! 5 is in the list, but it isn't at least 8, so the first promise catches him. Only 8 keeps them both. You can't cheat any more!

</details>

## Your turn

1. ask somebody to be the lazy packer(you are the boss) and note down the whole thing. That is your own guide on how to write a good promise

[Next: Chapter 14: How tungsten.w works inside](14-inside.md) | [Back to the contents](contents.md)
