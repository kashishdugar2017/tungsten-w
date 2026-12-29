# Chapter 15: Your own language

In this chapter you teach tungsten.w to speak **your** language!

## Why?

Nearly every programming language is in English. But most people in the world speak something else at home. They can think just as well, so why should they have to learn English first?

I would like to teach it to know every word in rust and write a short program in French!

## Teaching it a word

You need one line at the top of your file. First `word`, then your word, then `means`, and then the word that tungsten.w knows.

```tungsten
word vaada means ensures
```

*Vaada* is Hindi for "promise". From now on, you can start a promise with `vaada`!

## Which words can you teach?

- **At the start of a line**, you can swap anything: `ensures`, `demands`, and even Rust's own words, like `let` and `println!`.
- **Inside a promise**, you can swap all of the 25 words, like `even` and `at least`.

Your word can be more than one word long. "At least" is *kam se kam* in Hindi, and that works, too.

If you use a word for `println!`, leave a space after it: `bolo ("Namaste!");`

## The whole program

This is a party in Hindi.

```tungsten
word maano means let
word bolo means println!
word vaada means ensures
word maang means demands
word sam means even
word aur means and
word kam se kam means at least

maano cake = 12;
maano mehmaan = 5;
bolo ("Namaste! Aaj Party Hai!");
vaada cake sam aur cake kam se kam mehmaan
vaada mehmaan sam
bolo ("Chalo cake khaate hain!");
maang mehmaan kam se kam 10
```

Here are the words, so that you can read it:

| Hindi | English |
|---|---|
| *maano* | suppose |
| *bolo* | speak |
| *vaada* | promise |
| *maang* | demand |
| *sam* | even |
| *aur* | and |
| *kam se kam* | at least |
| *mehmaan* | guests |
| *Chalo cake khaate hain!* | Come on, let's eat cake! |

You can write it in Hindi letters, too, like `word वादा means ensures`.

## Break it!

I made this mistake myself! Spell one of your words wrong. Write `manno` instead of `maano`, and run it.

<details>
<summary><b>What happens?</b> (guess first, then click)</summary>

You get an error like this:

```text
expected one of `!`, `.`, `::`, `;`, `?`, `{`, `}`, or an operator, found `cake`
```

You never taught it the word `manno`, so it doesn't know what to do. tungsten.w is strict!

</details>

## Your turn

Use a program from any earlier chapter (or your own!) and make it into the language you grew up speaking

**That's the end of the book. Now go and promise something, in any language you like!**

[Back to the contents](contents.md)
