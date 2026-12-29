# Chapter 7: Many rooms: packages, crates and modules

In this chapter you will build a hotel! It has a kitchen, a pool, and one secret that the guests must never see.

## Why rooms?

A small program is like one room. But if you put the beds, the pancakes and the pool all in one room, you get wet pancakes! So a big program has rooms, too. Rust calls them **modules**.

## Three words

- A **module** is one room. You make it with `mod`.
- A **crate** is the whole hotel: one program, with all its rooms.
- A **package** is the ground that the hotel stands on: the folder that `cargo new` makes, with a `Cargo.toml` inside.

A crate is like a swimming academy inside there are changing rooms inside there are showers and also there is a pool inside there are lane ropes and flags

## Making a room

Here is the pool. It has one function inside it.

```rust
mod pool {
    pub fn swim(guests: i32) {
        println!("{} guests go WHOOP!", guests);
    }    
}
```

## Open doors and locked doors

Every function in a module has a locked door. Nobody outside can use it! If you want to open the door, you write `pub` in front. `pub` is short for public.

The kitchen has two functions. Everybody can order breakfast, but the recipe is a secret.

```rust
mod kitchen {
    pub fn breakfast(guests: i32) -> i32 {
        println!("Pancakes for {} guests!", guests);
        secret_recipe();
        guests * 2
    }

    fn secret_recipe() {
        println!("Shh! Add some cinnamon.");
    }
}
```

`breakfast` can use `secret_recipe`, because they are in the same room.

## The module tree

You can draw the whole hotel as a tree. The hotel is at the top, the rooms are its branches, and the functions are the leaves.

```text
hotel
├── kitchen
│   ├── breakfast        (open: pub)
│   └── secret_recipe    (locked!)
└── pool
    └── swim             (open: pub)
```

## Paths: how to find a room

To use something in a room, you write its **path**. You start at a room and go down the tree, with two colons at every step. It's like an address!

```rust
pool::swim(guests);
```

That means: go to the pool, and find `swim`.

There are two kinds of path:

- A **relative** path starts from where you are now, like "the second door on the left". `pool::swim` is one.
- An **absolute** path starts from the very top of the tree, like a full address with the city. In a normal Rust file, that's `crate::pool::swim`.

In a `.w` file, use the relative ones. tungsten.w puts your whole hotel inside its own `main`, so `crate::` can't find your rooms.

## A promise!

Every guest gets 2 pancakes, and there are 4 guests. So you can promise that the pancakes are a multiple of the guests, and that there are at least 8.

## The whole program

```rust
mod kitchen {
    pub fn breakfast(guests: i32) -> i32 {
        println!("Pancakes for {} guests!", guests);
        secret_recipe();
        guests * 2
    }

    fn secret_recipe() {
        println!("Shh! Add some cinnamon.");
    }
}

mod pool {
    pub fn swim(guests: i32) {
        println!("{} guests go WHOOP!", guests);
    }    
}

let guests = 4;
let pancakes = kitchen::breakfast(guests);
pool::swim(guests);

ensures pancakes multiple of guests
ensures pancakes at least 8
```

## Break it!

You're a very nosy guest. Add this line at the end, and run it again.

```rust
kitchen::secret_recipe();
```

<details>
<summary><b>What happens?</b> (guess first, then click)</summary>

You get an error like this:

```text
error[E0603]: function `secret_recipe` is private
```

"Private" means that the door is locked. Only the kitchen can use it!

</details>

## Your turn

1. Make a module tree but of a sports academy you go to
2. make another example not a hotel

[Next: Chapter 8: Lists and maps: the swimsuit drawer and valet parking](08-lists-and-maps.md) | [Back to the contents](contents.md)
