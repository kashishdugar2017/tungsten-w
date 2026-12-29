# Chapter 10: Generics, traits and lifetimes

In this chapter a swimmer and a duck jump into the same pool, and a sign points to a hotel that isn't there any more!

## Generics: a locker for anything

A locker at the pool doesn't care what you put in it. Shoes, goggles, or a sandwich: the locker is the same!

In Rust, you write `<T>` for "any type". T is just a name for "I'll tell you later".

```rust
struct Locker<T> {
    inside: T,
}
```

Now you can put a number in one locker, and a word in another one:

```rust
let shoes = Locker { inside: 2 };
let name = Locker { inside: "goggles" };
```

A generic is like a bread on one you can put jam on the other you can put tomatoes

## Traits: things that can do the same job

A swimmer and a duck are very different, but both can make a splash. A **trait** is a list of jobs that a type must be able to do.

```rust
trait Splash {
    fn splash(&self) -> i32;
}
```

It ends with a `;`, because the trait only says *what* the job is, and not *how* to do it. Everybody does it in their own way. The number that comes out is how big the splash is.

```rust
struct Swimmer;
struct Duck;

impl Splash for Swimmer {
    fn splash(&self) -> i32 {
        println!("SPLOOOSH!");
        100
    }
}

impl Splash for Duck {
    fn splash(&self) -> i32 {
        println!("SPLASH!");
        1
    }
}
```

## Both together

This function takes **any** type, but only if it can splash. A sandwich isn't allowed to jump in!

```rust
fn jump_in<T: Splash>(who: &T) -> i32 {
    println!("3, 2, 1, jump!");
    who.splash()
}
```

The `T: Splash` part is called a **trait bound**. It's like the rule at the edge of the pool: "Swimmers only!"

## Lifetimes: how long does it live?

When you borrow something with `&`, you only get a sign that points to it. But what if the sign says "Hotel this way", and somebody has knocked the hotel down? So Rust checks how long everything lives. That's its **lifetime**.

Nearly always, Rust works it out by itself. But this function gets two words, and gives one of them back. Rust can't know which one! So you write `'a`, which means: "What comes out lives only as long as both of these are still there."

```rust
fn longer<'a>(first: &'a str, second: &'a str) -> &'a str {
    if first.len() > second.len() {
        first
    } else {
        second
    }
}
```

## A promise!

A swimmer makes a bigger splash than a duck, "butterfly" is longer than "fly", and shoes come in pairs. You can promise all three!

## The whole program

```rust
struct Locker<T> {
    inside: T,
}

trait Splash {
    fn splash(&self) -> i32;
}

struct Swimmer;
struct Duck;

impl Splash for Swimmer {
    fn splash(&self) -> i32 {
        println!("SPLOOOSH!");
        100
    }
}

impl Splash for Duck {
    fn splash(&self) -> i32 {
        println!("SPLASH!");
        1
    }
}

fn jump_in<T: Splash>(who: &T) -> i32 {
    println!("3, 2, 1, jump!");
    who.splash()
}

fn longer<'a>(first: &'a str, second: &'a str) -> &'a str {
    if first.len() > second.len() {
        first
    } else {
        second
    }
}

let shoes = Locker { inside: 2 };
let name = Locker { inside: "goggles" };
println!("{} shoes and my {}", shoes.inside, name.inside);

let big = jump_in(&Swimmer);
let small = jump_in(&Duck);

println!("The longer word is {}", longer("fly", "butterfly"));

ensures big > small
ensures longer("fly", "butterfly") == "butterfly"
ensures shoes.inside even
```

## Break it!

Knock down the hotel! Add these lines at the end, and run it again.

```rust
let sign;
{
    let hotel = 5;
    sign = &hotel;
}
println!("{}", sign);
```

<details>
<summary><b>What happens?</b> (guess first, then click)</summary>

You get an error like this:

```text
error[E0597]: `hotel` does not live long enough
```

The hotel only lives inside the `{ }`. After the `}` it's gone, but the sign still points to it. Rust won't let you follow that sign!

</details>

## Your turn

1. Add a third jumper. Maybe an elephant!

**That was the last chapter about Rust. Next come the promises!**

[Next: Chapter 11: Your first promise: `ensures`](11-ensures.md) | [Back to the contents](contents.md)
