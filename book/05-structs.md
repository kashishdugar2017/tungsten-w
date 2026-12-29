# Chapter 5: Structs: a blank form

In this chapter you will make a form for suitcases. Then you will fill it in, and let promises check your packing!

## What is a struct?

Sometimes a lot of things belong together. A suitcase has an owner, some shirts, and some sun cream. You could make three variables, but what if you have ten suitcases? That's thirty variables!

A **struct** keeps them together. It's like a blank form: it says what to fill in, but it's still empty.

```rust
struct BlankForm {
    owner: String,
    shirts: i32,
    suncream: i32
}
```

The things inside a struct are called **fields**.

## Filling in the form

Now fill in one form for one suitcase. You write the name of the struct, and then every field with its answer.

```rust
let mut bag = BlankForm {
    owner: String::from("augustus"),
    shirts: 4,
    suncream: 200
};
```

You can use the same blank form again and again. One form, many suitcases!

A struct is like a blank form you find when you sign up for classes.

## Looking at one field

To look at one field, use a dot: first the suitcase, then a dot, then the field. So `bag.shirts` is the number of shirts in `bag`.

You can change a field the same way, but only if you wrote `mut`. Remember Chapter 3?

## Promises on a form

This is where tungsten.w helps. Nobody wants to fly without shirts, or with a litre of sun cream!

```rust
ensures bag.shirts at least 4
ensures bag.suncream at most 200
```

## The whole program

```rust
struct BlankForm {
    owner: String,
    shirts: i32,
    suncream: i32
}

let mut bag = BlankForm {
    owner: String::from("augustus"),
    shirts: 4,
    suncream: 200
};

ensures bag.shirts at least 4
ensures bag.suncream at most 200
```

## Break it!

Fill in the form again, but leave out the `suncream` line, and run it.

<details>
<summary><b>What happens?</b> (guess first, then click)</summary>

You get an error like this:

```text
error[E0063]: missing field `suncream` in initializer of `BlankForm`
```

Rust won't take a form that isn't finished!

</details>

## Your turn

1.Make a blank form and fill it in for many suitcases.
2.When you run it, you'll see two yellow warnings. Can you make them go away?

[Next: Chapter 6: Enums and match: which door?](06-enums.md) | [Back to the contents](contents.md)
