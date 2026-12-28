# Stage 02.2 - Constants & Shadowing

## Lesson 02.2 - Constants & Shadowing

- Apa itu constants dalam Rust.
- Perbedaan const dengan let.
- Aturan penamaan constants (HURU_KAPITAL dengan underscore).
- Compile-time evaluation pada constants.
- Apa itu shadowing.
- Perbedaan shadowing dengan mutability.
- Bagaimana shadowing dapat mengubah tipe data.

## Learning Objectives

- Memahami konsep constants dalam Rust.
- Memahami perbedaan antara const dan let.
- Mampu membuat constants dan menggunakannya dalam program.
- Memahami konsep shadowing dalam Rust.
- Mampu menggunakan shadowing untuk mengubah tipe data.

## Concepts Learned

- Constants in Rust: nilai yang dideklarasikan dengan `const`, wajib mencantumkan tipe data, dan dievaluasi pada compile-time.
- Variables in Rust: nilai yang dideklarasikan dengan `let`, default-nya immutable.
- Shadowing in Rust: mendeklarasikan variabel baru dengan nama yang sama menggunakan `let`, sehingga nilai (dan bahkan tipe data) bisa "ditimpa".

## Code Examples

```rust
fn main() {
    // Constants: tipe data wajib ditulis, nama pakai HURU_KAPITAL, dievaluasi saat compile-time.
    const APP_NAME: &str = "Rust Learning";
    const MAX_LOGIN_ATTEMPTS: u32 = 5;

    let username = "Ciko";

    // Shadowing: variabel `version` dideklarasikan ulang dengan `let`,
    // di sini tipe datanya berubah dari &str menjadi String (hasil to_owned + concat).
    let version = "1.0.0";
    let version = version.to_owned() + " - stable";

    // let mut: variabel biasa yang bisa diubah nilainya.
    let mut login_attempts = 0;
    login_attempts += 2;

    println!(
        "App Name: {}, MAX_LOGIN_ATTEMPTS: {}, Version: {}, Username: {}, Login Attempts: {}",
        APP_NAME, MAX_LOGIN_ATTEMPTS, version, username, login_attempts
    );
}
```

Hasil program:

```text
App Name: Rust Learning, MAX_LOGIN_ATTEMPTS: 5, Version: 1.0.0 - stable, Username: Ciko, Login Attempts: 2
```

## Practical Exercises

1. Buat constant baru, misalnya `const MAX_USERS: u32 = 100;`, lalu tampilkan nilainya.
2. Buat variabel dengan `let`, lalu shadow variabel tersebut dengan `let` baru yang mengubah tipe datanya (misalnya dari `&str` ke `String`).
3. Bandingkan shadowing dengan `mut`: buat variabel yang sama dengan dua cara berbeda dan rasakan perbedaannya.

## Understanding Check

1. Apa perbedaan antara `const` dan `let`?
2. Mengapa nama constant di Rust ditulis dengan HURU_KAPITAL dan underscore?
3. Apa perbedaan shadowing dengan `mut`?
4. Bisakah shadowing mengubah tipe data sebuah variabel? Berikan contoh.

## Problems & Solutions

Tidak menemukan masalah selama lesson ini. Satu hal yang perlu diperhatikan: constant wajib mencantumkan tipe data secara eksplisit (contoh: `const MAX_LOGIN_ATTEMPTS: u32 = 5;`), berbeda dengan `let` yang bisa infer tipe datanya.

## What I Learned

- Constant dibuat dengan `const`, wajib mencantumkan tipe data, dan nilainya dievaluasi pada compile-time.
- Nama constant menggunakan konvensi HURU_KAPITAL dengan underscore (contoh: `MAX_LOGIN_ATTEMPTS`).
- Shadowing dibuat dengan mendeklarasikan ulang variabel dengan nama yang sama menggunakan `let`.
- Shadowing berbeda dengan `mut`: shadowing membuat variabel baru (dan bisa mengubah tipe data), sedangkan `mut` hanya mengizinkan nilai variabel yang sama diubah.
- Shadowing dapat mengubah tipe data, contohnya `let version = "1.0.0";` (`&str`) lalu `let version = version.to_owned() + " - stable";` (`String`).

## Completion Checklist

- [v] Memahami konsep constants dalam Rust.
- [v] Memahami perbedaan antara const dan let.
- [v] Mampu membuat constants dan menggunakannya dalam program.
- [v] Memahami konsep shadowing dalam Rust.
- [v] Mampu menggunakan shadowing untuk mengubah tipe data.

