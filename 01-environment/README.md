# Stage 01 - Rust Environment & Cargo

## Learning Objectives

- Understand Rust toolchain.
- Understand Rust compiler.
- Understand Cargo.
- Set up Rust development environment.

## Environment

- OS: Windows 11
- Terminal: Git Bash
- Editor: VS Code
- Toolchain: Stable

## Toolchain Verification

- rustc 1.101.0
- cargo 1.101.0
- rustfmt 1.101.0
- clippy 1.101.0

## Concepts Learned

Write your understanding of:
- rustup : A tool for managing Rust toolchains.
- rustc : The Rust compiler that compiles Rust code into executable binaries.
- cargo : Rust's package manager and build system that simplifies project management, dependency handling, and building.
- rustfmt : A tool for formatting Rust code according to style guidelines.
- clippy : A linter for Rust that provides helpful suggestions and warnings to improve code quality.

## Practical Exercises

cargo run
   Compiling hello-rust v0.1.0 
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.32s                  
     Running `target\debug\hello-rust.exe`
Hello, world!

## Problems & Solutions

There was a one problem that I encountered when I was trying to run the cargo run command. an error message appeared say "error: could not find `Cargo.toml`" so when i researched about it, i found out that i've running the deleted folder in terminal from earlier, so i created new terminal and run the exact folders which contains the Cargo.toml file and it worked.

## What I Learned

I learned how to set up the rust development environment

## Completion Checklist

- [v] Rust installed correctly
- [v] Cargo works
- [v] Stable toolchain active
- [v] rustfmt available
- [v] Clippy available
- [v] First Rust project created
- [v] Project successfully executed
- [v] Documentation completed
