
---

# Solana Client with Leptos + Phantom Wallet 🦀⚡

**Project name:** `banksters_client`
**Date:** *December 2025*

---

## What is this thing?

This repo is part of my **“let’s learn Solana by doing questionable things”** project series.

Specifically, this is the **client-side app** for a very small, very innocent on-chain bank deposit/withdraw.
The matching **on-chain program** (the smart contract part) lives here:
➡️ *[link to be added]*

What does it do?

* Creates a bank account on Solana
* Operations: Deposit & Withdraw

That’s it.
Yes, that’s the whole feature set.
No, it was not easy.

---

## Why would anyone do this?

I wanted a **Solana web app** that runs in the browser with one strict rule:

> **Absolutely. No. JavaScript.**

* No JS
* No TS
* Not even “just a tiny script, I swear”

**Rust only.** Everywhere. 🦀

---

## The original (naive) plan

The plan was:

> “Just build a simple CSR front-end in Rust/Wasm. How hard can it be?”

Famous last words.

It turns out the **Solana SDK and Rust/Wasm** don’t always get along. After running into enough incompatibilities to question my life choices, I pivoted.

Instead of making things simpler, I did the logical thing:

✨ **I made it more complicated** ✨

---

## The current setup (aka: how this actually works)

I went full-stack with **Leptos**, all in Rust.

* **Frontend (Rust + Leptos):**

  * Compiles to Wasm
  * Runs in your browser
  * No JavaScript in sight

* **Backend (also Rust):**

  * Builds Solana transactions
  * Handles all the stuff Wasm really doesn’t want to do

* **Wallet magic:**

  * The browser signs and sends transactions using the **Phantom wallet extension**
  * You keep control of your keys (as it should be)

So yeah:

* Server builds the transaction
* Browser signs it
* Solana does Solana things

---

## Why this exists (besides pain)

This project is mostly about:

* Seeing how far a **Rust-only web stack** can be pushed
* Learning where Rust + Wasm + Solana play nicely… and where they absolutely do not
* Proving (mostly to myself) that you *can* build a Solana web client without JavaScript

Was this the easiest way to build a vote counter?
Absolutely not.

Was it a great learning experience?
Also yes.

---

## Final warning ⚠️

If you’re looking for:

* A production-ready app ❌
* Best practices ❌
* Minimal complexity ❌

You may want to look elsewhere.

If you’re into:

* Rust
* Solana
* Leptos
* And doing things the hard way for fun

…then welcome, and good luck 😄

---

Check this out:

<img src="assets/banksters.png" alt="Alt text" width="800" height="600">