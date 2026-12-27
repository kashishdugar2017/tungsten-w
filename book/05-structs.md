# Chapter 5: Structs: a blank form

In this chapter you will make a form for suitcases. Then you will fill it in, and let promises check your packing!

## What is a struct?

Sometimes a lot of things belong together. A suitcase has an owner, some shirts, and some sun cream. You could make three variables, but what if you have ten suitcases? That's thirty variables!

A **struct** keeps them together. It's like a blank form: it says what to fill in, but it's still empty.

✏️ **GAP 1 (code):** a struct called `Suitcase` with three things in it: `owner` (a `String`), `shirts` (an `i32`) and `cream` (an `i32`, in ml)

The things inside a struct are called **fields**.

## Filling in the form

Now fill in one form for one suitcase. You write the name of the struct, and then every field with its answer.

✏️ **GAP 2 (code):** a variable `bag` that can change: a `Suitcase` with an owner, 4 shirts and 150 ml of cream

You can use the same blank form again and again. One form, many suitcases!

A struct is like ✏️ **GAP 3 (words)**

## Looking at one field

To look at one field, use a dot: first the suitcase, then a dot, then the field. So `bag.shirts` is the number of shirts in `bag`.

You can change a field the same way, but only if you wrote `mut`. Remember Chapter 3?

## Promises on a form

This is where tungsten.w helps. Nobody wants to fly without shirts, or with a litre of sun cream!

✏️ **GAP 4 (code):** two promises: `bag.shirts` is at least 4, and `bag.cream` is at most 200

## The whole program

✏️ **GAP 5 (code):** the struct, the bag, the promises. Then change `bag.cream` to 1000, and make the cream promise again!

## Break it!

Fill in the form again, but leave out the `cream` line, and run it.

<details>
<summary><b>What happens?</b> (guess first, then click)</summary>

You get an error like this:

```text
error[E0063]: missing field `cream` in initializer of `Suitcase`
```

Rust won't take a form that isn't finished!

</details>

## Your turn

✏️ **GAP 6 (words):** what should the reader try?

[Back to the contents](contents.md)
