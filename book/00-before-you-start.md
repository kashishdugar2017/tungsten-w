# Chapter 0: Before you start

In this chapter you will get everything ready: Rust, VS Code and tungsten.w. Then you will run your first program!

## Step 1: Download Rust

Rust is a programming language. You need it because tungsten.w is basically Rust, but with promises.

1. Go to [rust-lang.org/tools/install](https://www.rust-lang.org/tools/install).
2. Download the installer and open it. (On a Mac or Linux, the page gives you one line to paste in the terminal.)
3. Follow what it says. On Windows, if it asks to install the Visual Studio C++ Build Tools, say yes.

## Step 2: Download VS Code

VS Code is for writing code.

1. Go to [code.visualstudio.com](https://code.visualstudio.com).
2. Download it, open it, and follow what it says.

## Step 3: Make a folder called Tungsten

Make a new folder on your Desktop, and name it `Tungsten`.

## Step 4: Download tungsten.w

1. Go to [github.com/kashishdugar2017/tungsten-w](https://github.com/kashishdugar2017/tungsten-w).
2. Click the green **Code** button, and then **Download ZIP**.
3. Unzip it, and put the `tungsten-w-master` folder inside your `Tungsten` folder.

## Step 5: Open the terminal

A terminal is like a place where you tell it, "Run this program!"

1. Open VS Code.
2. Click **File**, then **Open Folder**, and choose your `Tungsten` folder.
3. Click **Terminal**, then **New Terminal**.

First check that Rust is there. Type:

```text
rustc --version
```

If you see `rustc` and some numbers, it works! If not, close VS Code, open it again, and try once more.

## Step 6: Get into the folder

`cd` goes into a folder. It's like saying "this one!"

```text
cd tungsten-w-master
```

## Step 7: Run it!

```text
cargo run
```

You will see:

```text
Promise broken: line 4: ensures score < 10
Promise broken: line 6: demands score < 10
```

You ran tungsten.w! The promises are broken on purpose, so that you can see what it looks like.

## Save your work!

Press **Ctrl + S** to save. (On a Mac it's **Cmd + S**.) Do it every few minutes, and always before you run your program. If you don't save, tungsten.w runs the old one!

How do you know if it's saved? Look at the file's name at the top of VS Code. A dot next to it means "not saved yet".

Three more keys that help:

- **Ctrl + Z** takes back your last change. (On a Mac: **Cmd + Z**.)
- **Up arrow** in the terminal brings back the last thing you typed there.
- **Ctrl + C** in the terminal stops a program that won't stop.

## If it doesn't work

Did you get this?

```text
error: could not find `Cargo.toml`
```

Don't panic! Look at what folder you are in. Is it the one you're supposed to be in? Type `dir` to see what's inside. If you can't see `Cargo.toml`, use `cd` to go into the right folder.

[Next: Chapter 1: Hello, world!](01-hello-world.md) | [Back to the contents](contents.md)
