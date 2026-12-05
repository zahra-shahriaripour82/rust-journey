# Ownership in Rust, for a TypeScript developer

## 1. The problem Rust solves

TypeScript (JavaScript) has a garbage collector. It searches for memory that is not used anymore, and after that frees it. But it has some problems too: it runs in the background and takes extra time, and we don't know exactly when memory is freed.

In languages where the programmer frees memory by hand, many things can go wrong:

- the programmer forgets to free memory (a memory leak), or the program is very big and it's hard to free everything by hand;
- the program frees memory twice (double free);
- the program uses memory after it was freed (use after free).

Rust has no garbage collector. Instead, the **compiler** checks the ownership rules before the program runs. Memory is freed at a known moment: when its owner goes out of scope.

## 2. Ownership: one owner

The 3 ownership rules:

1. Every value has an owner.
2. A value has only one owner at a time.
3. When the owner goes out of scope, the value is dropped (freed).

If we pass a value to a function, or write `let b = a;`, the value moves: it has a new owner, and the old owner is gone. We can't use `a` anymore (E0382).

In TypeScript it's different:

```ts
const a = [1, 2];
const b = a; // a and b share the SAME array
b.push(3);
console.log(a); // [1, 2, 3]: a changed too!
```

In Rust, `let b = a;` moves the Vec, so there's always only one owner, and nobody can change the data "behind your back".

Numbers don't have any value on the heap, so no move happens: the value is just copied (they are Copy), and both variables stay usable.

When the owner goes out of scope, the value is dropped.

## 3. Borrowing: & and &mut

A reference lets another variable use our value **without owning it**. With `&` we can only read the value, and with `&mut` we can read and change (write) it.

The rule: at the same time, we can have **many `&` OR one `&mut`**, but not both together.

Why does this rule exist? Look at this:

```rust
let mut v = vec![1, 2, 3];
let first = &v[0];   // a reader
v.push(4);           // ❌ needs &mut v
println!("{}", first);
```

`push` may need more space, so it can move the Vec's data to a new, bigger place on the heap and free the old one. Then `first` would point to freed memory (use after free). The rule stops this at compile time.

## 4. Slices: &str and &[T]

A slice is a reference to a part of a String (or a Vec). It is a fat pointer with 2 things inside: an address (where the part starts) and a length.

`"hello"` is a `&str` because the text is stored **inside the compiled program**, not on the heap. We only get a borrowed view (a slice) of it, and it lives as long as the program (`'static`).

Function parameters should be `&str` and not `&String`, because `&str` accepts many types of input: a `&String`, a literal like `"hi"`, and a part like `&s[1..4]`. A `&String` parameter accepts only a `&String`.

## 5. A diagram

```rust
let s = String::from("hello");
let r = &s;
let t = &s[1..4];
```

```
Stack                         Heap
s │ ptr ● ──────────────►  h e l l o
  │ len 5                    ▲
  │ cap 5                    │
r │ ptr ● ──► s              │
t │ ptr ● ───────────────────┘
  │ len 3
```

- `s` owns the text on the heap (pointer, length 5, capacity 5).
- `r` is a normal reference: only 1 address, and it points to `s` on the stack.
- `t` is a slice: an address that points to the `e` on the heap, and a length of 3. So `t` is `"ell"`.

## 6. Four errors, and how to fix them

- **E0382 (use of moved value):** we use a value that now has a new owner. **Fix:** borrow it (`&a`) instead of moving it, or use `.clone()` if we really need two copies.
- **E0499 (two mutable borrows):** we use two `&mut` to the same value at the same time. **Fix:** finish using the first `&mut` before making the second one.
- **E0502 (`&mut` while `&` is in use):** we change a value (`&mut`) while a reader (`&`) is still used later, like the `push` example in section 3. **Fix:** reorder the code, so the reader's last use comes before the change.
- **E0106 / E0515 (returning a reference to a local):** a function returns a reference to its own local variable, but that variable is dropped when the function ends, so the reference would point to nothing. **Fix:** return an owned value (`String`) instead of `&str`.

## 7. My cheat sheet

- I only want to **read** the value → `&T` (for text `&str`, for lists `&[T]`).
- I want to **borrow and change** the value → `&mut T`.
- I want to **keep it or give it away** (take ownership) → `T`.
- Return `&str` only if it points into a parameter or a literal. If the function creates **new** text → return `String`.

✅ A model answer (for review )

    Show the model answer

1. The problem. In TypeScript, a garbage collector runs in the background and frees memory "later" when nothing uses it. In C, the programmer frees memory by hand, which causes bugs: freeing twice (double free), or using memory after it's freed (use after free). Rust has no garbage collector. Instead, the compiler checks ownership rules, and memory is freed at an exact, known moment.

2. Ownership. (1) Every value has an owner. (2) There's only one owner at a time. (3) When the owner goes out of scope, the value is dropped (freed). let b = a; with a String moves it: b is the new owner, and a can't be used anymore (E0382). In TS, a and b would share the same object. Numbers are Copy (small, no heap), so let y = x; just copies them, and both stay usable.

3. Borrowing. A reference (&x) lets you use a value without owning it. & = read only, and you can have many. &mut = read and change, and you can have only one, with no readers at the same time. Many readers OR one writer. Why: if first = &v[0] and then v.push(4) moves the Vec's data to a bigger place on the heap, first would point to freed memory. The rule stops that at compile time.

4. Slices. A slice is a reference to part of a String or Vec. Inside: an address + a length (a "fat pointer"). "hello" is a &str because the text lives inside the program file, and you just get a view of it. Parameters should be &str, because &str accepts a &String, a literal and a part, while &String accepts only a &String.

5. Diagram.

Stack Heap
s │ ptr ● ──────────────► h e l l o
│ len 5 ▲
│ cap 5 │
r │ ptr ● ──► s │ (r points to s on the stack)
t │ ptr ● ───────────────────┘ (t points to the 'e' on the heap)
│ len 3 → t is "ell"

6. Errors.

   E0382: you used a value after it moved. Fix: borrow (&a) instead of moving, or .clone() if you really need two copies.
   E0499: two &mut to the same value at once. Fix: finish using the first one before making the second.
   E0502: a &mut (change) while a & (reader) is still in use. Fix: reorder, so the reader's last use comes before the change, or copy the value out.
   E0106 / E0515: returning a reference to a local variable, which is dropped when the function ends. Fix: return an owned value (String) instead.

7. Cheat sheet.

   Only reading → &T (and &str / &[T] for text and lists).
   Need to change it → &mut T.
   Need to keep it or give it away → T (take ownership).
   Return &str only if it points into a parameter or a literal. New text → return String.
