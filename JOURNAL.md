## Week 1 Day 1

- Learned: how to install rust and run first program
- Confused by: rustc
- Open question:---

## Week 1 Day 2

- Learned: `cargo check` only checks code and makes no program; `cargo build` makes it in
  target/debug; `--release` is much faster because of optimizations.
  `=` replaces a value, `+=` adds to it (my challenge bug!).
- Confused by: why I can't run cargo in the rust-journey folder (needs Cargo.toml).
- Question: why did the optimizer remove my loop without black_box?

## Week 1 Day 4: Guessing game

- Learned: built the guessing game with the rand crate (rand@0.8.5, because newer
  versions renamed the functions). `mut` = I can change my own variable;
  `&mut` = I lend my variable to another function so it can change it (read_line).
  Warnings can show real bugs ("never read" = I counted but never printed).
- Confused by: why `&counter += 1` failed (& makes a reference, not the number).
- Question: why does Rust need references at all? Why not just give the variable?

## Week 1 Day 5: Functions, control flow, tuples, arrays

- Learned: a function returns its last expression (no `;`). Adding `;` throws the
  value away and returns `()`. Function signatures always need types (a contract).
  A function can return several values as a tuple: (min, max, avg, sum).
  Started Rustlings: shadowing (`let` again) can change a variable's type; `mut` can't.
- Confused by: statements vs expressions at first; how to start Rustlings.
- Question: how do I return a list whose length isn't fixed (not always 10)?

## Week 2 Day 1: Stack, heap, memory bugs

### The 5 memory bugs (one sentence each)

1. Memory leak: the program never frees memory, so memory use keeps growing.
2. Double free: the program frees the same memory twice, which can corrupt
   memory and crash the program.
3. Use after free: the program frees memory but then still uses it.
4. Dangling pointer: a pointer that points to memory that is already freed.
5. Buffer overflow: the program reads or writes past the end of its memory.

### How my previous language (JavaScript) prevents them

1. Leak: the garbage collector frees memory that nobody uses.
2. Double free: I never free memory myself, the garbage collector does it.
3. Use after free: memory is only freed when nobody uses it anymore.
4. Dangling pointer: same reason as 3.
5. Buffer overflow: it checks every index (arr[10] gives `undefined`,
   Rust stops the program with "index out of bounds").

### What the garbage collector costs

- Cost 1: pauses: the GC sometimes stops or slows the program.
- Cost 2: extra memory: the GC needs spare room to work.
- Cost 3: no control over WHEN memory is cleaned up.

### Learned / Confused by / Question

- Learned: every function call adds a stack frame, and the stack grows down
  (addresses get smaller). The stack is small (~8 MB): too many calls or a
  10 MB array = stack overflow. A Box value on the heap survives after
  its function ends.
- Confused by: recursion in Step 4 (a function calling itself).
- Question: without a garbage collector, how does Rust know when to free
  heap memory?

  ## Week 2 Day 2: Tools (fmt, Clippy, rust-analyzer, dbg!, debugger)

- Learned: `cargo clippy` suggests better Rust: no `return` at the end,
  `sum += n` instead of `sum = sum + n`, `if ok` instead of `if ok == true`.
  In `for n in numbers`, n is the VALUE, not the index, so `sum += n`, not `numbers[n]`.
  The debugger: breakpoint (red dot), F5 = continue, Variables panel, Call Stack
  panel shows the stack frames live (sum on top of main).
  Bug found with the debugger: `while i < numbers.len() - 1` stops one step
  too early, so i = 4 never appears and the last number (50) is never added.
  Fix: `while i < numbers.len()`.
- Confused by: VS Code setup: format on save, rust-analyzer needs the folder
  with Cargo.toml, and F5 while launch.json is open just reopens launch.json.
- Question: why is `for n in numbers` safer than an index loop?

## Week 2 Day 3: Unit converter

- Learned: built a 6-option unit converter with a menu loop and small functions
  (one job each). `stdin` = the keyboard input channel; read_line writes into a
  String (including the Enter key "\n"), .trim() removes it and gives a &str view,
  .to_string() makes an owned copy that can leave the function.
  match needs the same type on both sides, so `match choice.as_str()`.
  Variables in different functions are separate (different stack frames),
  so it's not shadowing.
  Found a copy-paste bug: miles → km printed "miles". The compiler can't catch
  wrong text; only testing can.
- Confused by: String vs &str, and when to use each.
- Question: how do I test my conversion functions automatically?

## Week 2 Day 4: Tests for the unit converter

- Learned: a test is a function marked #[test] inside `#[cfg(test)] mod tests`,
  with `use super::*;` so it can see my functions. `cargo test` runs them all.
  assert_eq!(a, b) checks a == b; on failure it shows "left" (what I got) and
  "right" (what I expected). 0.1 + 0.2 is NOT 0.3 in binary, so for f64 I use
  approx_eq (difference < 1e-9) with assert!.
  Tests make clean-up safe: change code, run cargo test, all green = nothing broke.
- Confused by: my tests had errors: a test with the same name as the function
  (it called itself!), and `1` instead of `1.0` (integer vs f64).
- Question: can tests also check what the menu prints, not just the functions?

## Week 2 Day 5: Practice (Exercism + Rustlings)

- Done: 2 Exercism exercises (Raindrops and \_\_\_). Rustlings: not finished,
  quiz1 and primitive_types still to do.
- Learned: a function with `-> String` must RETURN text; println! only prints.
  `match` runs only ONE branch, so when several things can be true at the same
  time (15 → "PlingPlang"), use separate `if`s. `match` compares patterns,
  `if` checks conditions.
  Build text step by step: String::new() + push_str(...), check with is_empty().
  `break` only works inside a loop.
  An if/else as the last expression is the return value: both branches must
  have the same type (n.to_string() and result are both String).
- Confused by: when to use match vs if.

## Week 3 · Day 1: Ownership and moves

**What I learned**

- Variables live on the stack. `Box::new(5)` puts the 5 on the heap,
  and the variable only holds a pointer to it.

  The goal of ownership is to prevent undefined behavior, like double free and use after free, at compile time.

- `let b = a;` with a Box is a **move**: a gives ownership to b.
  Only the pointer is copied, not the heap data. After that, a can't be used.
- There are 3 ways to move a Box: `let b = a;`, passing it to a function,
  and returning it from a function.
- Simple values like `i32` are copied, not moved, so both variables still work.
- A moved-from `mut` variable can get a new value: `a = Box::new(2);`
- I can't free memory myself in Rust. The owner frees it automatically,
  exactly once.

**Why Rust does this**
If a and b both owned the same Box, both would free it at the end.
That's a double free (or a use after free). One owner means one free.

**My predictions**

- First try, Programs 1 to 5: I got all of them wrong, because I didn't know
  that `let b = a;` moves ownership.
- After learning the rule, I got 3/3 on the new programs (A, B, C).

**Error to remember**
E0382 "borrow of moved value": I used a variable after its value moved away.

## Week 3 · Day 2: Drop, String/Vec moves, clone

**What I learned**

- A value is **dropped** (freed) when its owner reaches the end of its scope `}`.
  Only the owner frees it, exactly once.
- Pointing to a box is not enough. Only the **owner** frees it.
  That's why `let b = a;` doesn't cause a double free: only b owns it.
- `String`, `Vec` and `HashMap` have a box inside (their data is on the heap),
  so they **move** just like `Box`.
- After a move, the old variable may point to freed memory
  (like `first` after `push_str` in the Ferris example). Rust forbids using it,
  so there's no use after free.
- `.clone()` is a **deep copy**: it copies the heap data too. `let b = a;` is
  a **shallow copy** of the pointer, plus a move.
- Clone costs time and memory, so Rust never does it automatically.
- Moving a value inside a loop fails the 2nd time, because it's already gone.

**My predictions**

- Step 3: 5/5 correct! (Yesterday 0/5.)

**Rustlings**

- move_semantics 1 to 3: \_\_\_ (what I fixed: `mut`, `.clone()`, `mut` parameter)

**Errors to remember**

- E0382: used a value after it moved
- E0425: cannot find value, because the variable is out of its scope

## Week 3 · Day 3: Copy vs move, and Drop

**Copy vs move**

- Copy types live only on the stack and own nothing on the heap:
  integers, floats, `bool`, `char`, and tuples/arrays made only of those.
  Rust copies them automatically, so both variables still work.
- Types that own heap memory (`String`, `Vec`, `Box`) are NOT Copy. They move.
- My easy test: "Does it own something on the heap?" Yes means it moves.
- One non-Copy part makes the whole thing move: `(i32, String)` moves.

**Why String can't be Copy**
A String is a small card on the stack (address, length, capacity).
The letters are on the heap. A Copy would copy only the card, so there would be
2 cards with the same address and 2 owners of 1 heap buffer.
At the end, both would free it, which is a double free (undefined behavior).
So Rust gives only 2 options: move (1 owner) or clone (2 separate copies).

**Watching drops with `impl Drop`**

- `impl Drop` runs my code automatically when a value is freed.
- A value is dropped at the `}` of its owner's scope, even inside an inner block.
- At the end of a scope, drops happen in REVERSE order (last made, first dropped).
- Moved into a function: dropped when THAT function ends.
- Moved in and returned: not dropped in the function. The new owner drops it later.
- `let b = a;`: only ONE drop. Ownership prevents a double free, and now I saw it!
- `a = new_value;`: the old value is dropped immediately, so there's no leak.

## Week 3 · Day 4: Ownership through functions

**What I learned**

- Passing a value to a function works like `let parameter = argument;`:
  a `String`/`Vec` MOVES in, and an `i32` is COPIED.
- If a function takes ownership and doesn't give it back, the value is
  dropped when that function ends.
- Returning a value MOVES it out to the caller, so it is NOT dropped
  when the function ends.
- To compute something AND keep my String, I return both in a tuple:
  `fn count_vowels(text: String) -> (String, usize)` and then
  `let (name, vowels) = count_vowels(name);`
- A function that changes a value can just return it:
  `fn shout(mut text: String) -> String` (same pattern as `fill_vec`).

**What I built** (week3_give_back)

- `count_vowels`: returns (String, usize)
- `shout`: uppercase + "!", returns the String
- `sum_and_len`: returns (Vec<i32>, i32, usize)

**Why this is clumsy**
For every function I had to make the return type bigger, unpack a tuple,
and remember to give the value back, just to count vowels!
Next week, borrowing (`&`) will let a function LOOK at a value
without owning it, so nothing needs to be given back.

**New tools**

- `.chars()`: goes through a String one char at a time
- `"aeiou".contains(c)`: checks if a char is in a string
- `.to_uppercase()`, `.push('!')`

## Week 4 · Day 1: References and borrowing (part 1)

**What a reference is**

- `&x` creates a reference: a pointer that does NOT own the data.
  This is called borrowing. It's like lending a book instead of giving it away.
- `fn count_vowels(text: &String)` only looks at the String. When the
  function ends, nothing is freed, so there's no need to give it back
  with tuples like last week.

**Dereferencing (`*`)**

- A Box is like a locker key. `*x` means "open the locker":
  `*x` reads the value, and `*x += 1` changes it.
- I rarely write `*` myself. With the dot (`x.abs()`, `s.len()`) and
  `println!`, Rust adds `*` and `&` automatically.

**The big rule: aliasing XOR mutation**

- Data can be reached by many names (aliasing) OR changed (mutation),
  but not both at the same time.
- Why: `let num = &v[2]; v.push(4);`: push may move v's data to a
  new place and free the old one, so num would point to freed memory
  (use after free).

**Permissions R / W / O**

- R = read, W = write, O = own (move or drop).
- `let x` → R O, and `let mut x` → R W O.
- While `&x` is in use, x loses W and O (it keeps R).
- A reference lives only until its LAST USE, not until the end of main.
  After that, the owner gets its permissions back.
- My 2-step check: (1) find where the borrow starts and its last use,
  (2) is the data changed between them? If yes → error E0502.

**My predictions**

- 3/4 correct. I got Program 2 wrong: it compiles because `num` was
  last used BEFORE `push`. Moving one line can fix a borrow error!
- Note for next time: write the permissions after EACH line, because
  they change.

## Week 4 · Day 2: Mutable references + passgen step 1

**`&mut`: borrow to change**

- `fn shout(s: &mut String)` can change the String without owning it.
- I write `&mut` in both places: the parameter type and the call `shout(&mut text)`.
- The variable must be `let mut`.

**The rule: many readers OR one writer**

- Many `&` can exist at the same time (read only).
- Only ONE `&mut` at a time, and no `&` while it's in use.
- While `&mut x` is in use, x loses R, W and O. Everything comes back
  after the reference's last use.
- Errors: E0499 = two `&mut` at once. E0502 = `&` and `&mut` mixed.

**Lifetime = from birth to last use**

- A reference is born where it's created, and dies at its last use.
- With if/else, each branch can have a different last use, so I check
  each branch separately.

**Data must outlive its references**

- A reference can never live longer than the data it points to.
- I can't return `&` to a local variable (it's freed at the end of
  the function). Fix: return the value itself.
- "missing lifetime specifier" = Rust doesn't know where a returned
  reference comes from. Lifetimes (`'a`) come later.

**Passgen step 1** 🔐 (own repo: ~/Documents/Rust_tut/passgen)

- `add_chars(&mut Vec<char>, &str)`: pushes each char into the list
  (`&mut` because it changes the list).
- `build_charset(...)`: lowercase always, plus upper/digits/symbols
  if true → 75 chars.
- `generate(&Vec<char>, length)`: a loop runs `length` times, and each
  round picks a random index with `rng.gen_range(0..len)` and pushes
  one char (`&` because it only reads).
- `rand::thread_rng()` is a secure "dice machine". It needs `mut`
  because it changes its state with every roll.

**What I learned from my mistakes**

- I forgot the loop at first, so the password had only 1 character.
- `push` returns nothing, so there's no need for `let x = ...push()`.
- Use the weakest borrow that works: `&` to read, `&mut` to change.

## Week 4 · Day 3: WHY aliasing XOR mutation

**The forbidden program**
let first = &v[0]; v.push(4); println!("{}", first); → error E0502.
It looks harmless, but it can be a real use after free.

**What I saw (real addresses)**

- A Vec has pointer, len and cap on the stack.
- When len == cap and I push, the Vec gets a BIGGER space, copies the
  items, and FREES the old space.
- In my output, the address stayed the same at push 4 (it grew in place),
  but CHANGED at push 7. The data really moved!
- push only SOMETIMES moves the data. Rust can't know when, so it
  forbids the combination always.

**Why the rule exists**

- `first` is an alias (a second way to reach v's data).
- `push` is a mutation, and it may move the data.
- After the move, v knows the new address, but `first` still points to
  the OLD, freed place → use after free 💥 (a common security hole in C/C++).
- So Rust says: while an alias is alive, no mutation. That's aliasing XOR mutation.

**Two fixes for E0502**

1. Copy the value instead of borrowing: `let first = v[0];` (i32 is Copy)
2. Finish using the reference before the change (move the line up)

**Extra things I learned**

- Vec doubles its capacity (3 → 6 → 12) so it doesn't have to move often.
  `Vec::with_capacity(n)` reserves space in advance.
- `is_ascii_uppercase()` = only A–Z. `is_uppercase()` = capitals in any
  language. For passgen I use the ascii versions.

**Passgen step 2** 🔐

- `count_kinds(&String) -> (usize, usize, usize, usize)` counts lower,
  upper, digits and symbols. The 4 numbers always add up to the length.
- It takes `&` because it only reads, so `password` is still usable
  after the call.
- This is the first piece of the strength checker.

## Week 4 · Day 4: Fixing ownership errors

**My 3-question method**

1. What does the error say? (borrow starts → change/move → later use)
2. What would go wrong in memory? (double free, use after free, dangling reference)
3. What do I actually want? → then pick the fix.

**The standard fixes**

- Return the owned value (`String`, `Vec`) instead of `&` to a local.
- Use `&mut` when I need to change through a reference.
- Reorder: finish reading before changing.
- Borrow (`&`) instead of moving, when I only need to look.
- `.clone()` when I really need my own copy (it's fine for small data,
  but it shouldn't be a lazy fix).

**My 5 fixes**

1. `default_symbols() -> &Vec<char>`: failed because the local Vec dies
   at the end (dangling). Fixed by returning `Vec<char>`. (E0106)
2. `add_bang(&String)`: failed because `&` is read only. Fixed by
   `&mut String` + `&mut p`. (E0596)
3. password history: failed because `last` points into the Vec and push
   may move the data. Fixed by reordering (print first) OR `.clone()`. (E0502)
4. `let first: String = history[0];`: failed because taking it out would
   leave 2 owners (double free). Fixed by `&history[0]`. (E0507)
5. `show(password: String)`: failed because show took ownership and freed
   it. Fixed by `show(&String)`, since it only reads. (E0382)

**4 ways to return a string from a function**

- Return `String` (move it out): the most common.
- Return `&'static str` for fixed text, which lives forever.
- `Rc<String>` for shared ownership (Week 15).
- The caller passes `&mut String` and the function fills it.
- The real questions: how long should it live? Who should free it?

**Good to know**
Sometimes Rust rejects programs that are actually safe (like borrowing two
different array elements). Rust is careful, and there are special tools for that.

## Week 4 · Day 5: Choosing &, &mut, or ownership

**My rule of thumb**

- Start with `&` (read only).
- Use `&mut` if the function must change the caller's value.
- Take ownership (no `&`) only if the function must KEEP the value or use it up.
- A function named `into_...` usually takes ownership, so my value is gone after.

**My 3 functions**

- `sum(v: &Vec<i32>)`: WHY: it only reads the numbers.
- `double_all(v: &mut Vec<i32>)`: WHY: it changes the numbers in place.
- `into_largest(v: Vec<i32>) -> Option<i32>`: WHY: it takes the list
  (I'm done with it). It returns `Some(largest)`, or `None` for an empty list.

**My mistakes (and what I learned)**

- It's `v.len()` (a method with `()`), not `v.length`.
- A loop over positions needs a range: `for i in 0..v.len()`.
- `i` is the position and `v[i]` is the number. Add `v[i]`, not `i`.
- I need my own variable (`let mut total = 0;`). `sum` is the function's name.
- Lines that change something (`v[i] *= 2`, `x += 1`, `push`) don't need `let`.

**Rustlings move_semantics 1–5**

- #2 without clone: `fill_vec(&Vec<i32>)` borrows and builds a NEW Vec.
  Two different lists always need a copy somewhere. The only question is
  who makes it (the caller with `.clone()`, or the function).
- #4: reorder, so the first `&mut` is finished before the second one is created.
- #5: `mut data: String` in a parameter is OK: once the String is moved in,
  the function is the new owner and can decide to change it.
  `mut` belongs to the variable, not the value.

**Passgen step 3** 🔐

- `add_to_history(&mut Vec<String>, String)`: &mut because it adds to the
  history, and ownership because the history must keep the password.
- `print_history(&Vec<String>)`: only reads.
- The history lives only in memory (never save passwords as plain text!).
  Later, in the web UI, it can become a "recently generated" list.

## Week 4 · Day 6: Practical test + knowledge check

**The practical: removing zeros in 2 ways**

- `without_zeros(&Vec<i32>) -> Vec<i32>`: builds a NEW list and keeps the
  original. Use it when the caller still needs the old list ("before/after").
- `remove_zeros_in_place(&mut Vec<i32>)`: changes the list itself. Use it
  when the old version isn't needed anymore (it saves memory).

**The trap in remove_zeros_in_place**

- `v.remove(i)` makes the rest of the list slide LEFT, and the list gets shorter.
- `for i in 0..v.len()` calculates the length once at the start, so later
  the index goes out of bounds → panic "index out of bounds".
- `i += 1` after every round skips the item that slid into position i
  (with `0, 0` side by side, one zero stays).
- Fix: a `while i < v.len()` loop, and only `i += 1` when I KEEP the item.
- Analogy: people in a line. If #2 leaves, the next person steps into #2,
  so I check #2 again.
- It was hard, and I used the answer to understand it. That's OK.

**Knowledge check: 1 ✅, 3 🟡**

- Rules: (1) many & OR one &mut, never both at once.
  (2) A reference must not outlive its data.
- &v[0] + push → USE AFTER FREE (the reference reads freed memory),
  not double free.
- Dangling reference: points to freed memory. Rust checks at compile time
  that data outlives all its references.
- Fixes for E0502: reorder, copy/clone, restructure (e.g. keep an index).
  Adding `mut` does NOT fix it.

**Coming soon**

- `&[i32]` (a slice) is more flexible than `&Vec<i32>` → Week 5.
- `v.retain(|&x| x != 0)` does the same thing in one line (a closure,
  like a TS arrow function) → Week 14.

**Week 4 in one sentence**
Borrowing lets me lend a value (& to read, &mut to change) without giving
it away, and Rust makes sure no reference ever points to freed memory.

## Week 5 · Day 1: Slices 🍕

**What a slice is**

- A slice is a VIEW of part of a String, Vec or array. It does NOT copy anything.
- `&s[0..5]` = positions 0 to 4 (5 not included). Shortcuts: `[..5]`, `[6..]`, `[..]`.
- Inside a slice there are only 2 things: an address (where it starts) and a
  length. That's a "fat pointer" (16 bytes instead of 8, and I checked).
- Types: a slice of text is `&str`, and a slice of numbers is `&[i32]`.
- Text in quotes ("hello") is also a `&str`. It points into the compiled program,
  so it lives forever.

**A slice is a borrow**

- While a slice is in use, the String can't change (E0502). Same rule as Week 4.
- Why that's GOOD: if `first_word` returned a NUMBER (5), the number could
  silently go out of date after `s.clear()`. A slice is tied to the String,
  so the compiler catches the bug before the program runs.
- Analogy: a paper note "seat 5" vs a real ticket tied to the seat.

**&str vs &String as a parameter**

- `&String` only accepts a String.
- `&str` accepts a String, "text in quotes", and a part of a String.
- Rule: if a function only reads text, use `&str`. For lists, use `&[T]`
  instead of `&Vec<T>`.

**UTF-8 warning**

- Slice positions count BYTES, not letters.
- "سلام" = 4 letters but 8 bytes. `&s[0..1]` panics because it cuts in the
  middle of a letter. Use `.chars()` for non-English text.

**My functions**

- `first_word(&str) -> &str`: finds the first space and returns everything before it.
- `second_word(&str) -> &str`: finds the first space, start = i + 1, then reuses
  `first_word(&s[start..])`. With no space, start = len, so it returns "".
- `last_n(&[i32], n) -> &[i32]`: returns `&v[v.len() - n..]`. I must check
  `n >= v.len()` first, because `5 - 10` on usize can't be negative → overflow panic.
  It works with a Vec AND an array.

**Passgen** 🔐

- Changed to slice parameters: `generate(&[char], ...)`, `count_kinds(&str)`,
  `print_history(&[String])`. Nothing in main changed, and Clippy's warning is gone.

**Check questions: 5/5** ✅

## Week 5 · Day 2 + 3: Strings, UTF-8, lifetimes as an idea

**String vs &str**

- `String` = my own notebook: it owns the text on the heap and can grow
  (`push`, `push_str`). On the stack: ptr + len + cap.
- `&str` = a photo of some pages: a borrowed, read-only view. On the stack: ptr + len.
- Both are ALWAYS valid UTF-8.
- To join strings, `format!("{}-{}", a, b)` is the easiest, and it doesn't move anything.

**UTF-8**

- Characters use 1 to 4 bytes: `h` = 1, `é` / `س` = 2, `🦀` = 4.
- `s.len()` counts BYTES, and `s.chars().count()` counts CHARACTERS.
  "héllo 🦀" = 11 bytes but 7 chars. "سلام" = 8 bytes but 4 chars.
- `s[0]` is not allowed (E0277), because byte 0 might be only half a letter.
  Use `.chars()` to go letter by letter.
- `c.to_uppercase()` can give MORE than one char: `ß` → `SS`!

**capitalize_first(&str) -> String**

- Loop over `.chars()`, uppercase the first one, keep the rest.
- It returns a `String` because it creates NEW text, and new text needs an owner.

**Lifetimes, as an idea**

- A function can return a reference ONLY if it points to something that still
  exists after the function ends:
  ✅ a parameter's data (`&s[0..1]`)
  ✅ text in quotes (`&'static str`, which lives forever)
  ❌ anything created inside the function (E0106 / E0515)
- My mistake: I thought `make_greeting` compiles because the String is on the heap.
  But heap data lives only as long as its OWNER. When `s` is dropped at the end of
  the function, its heap memory is freed too. And `&s` points to `s` on the stack,
  which disappears with the stack frame.
- A reference never keeps anything alive. To keep data alive, return the OWNER (`String`).

**Passgen: strength checker** 🔐

- `strength(&str) -> &'static str` gives points: length ≥ 8 / 12 / 16 (+1 each),
  plus +1 for each kind (lower, upper, digit, symbol). 0–3 = weak,
  4–5 = medium, 6–7 = strong.
- It reuses `count_kinds`, and it uses `chars().count()` (characters, not bytes).
- It returns `&'static str` safely, because "weak"/"medium"/"strong" live forever.
- `password123` is weak: short, with no uppercase and no symbols.

**Predictions:** 3/4 (I got Function 3 wrong).

## Week 5 · Day 4+5: Ownership recap, refactor, Exercism, passgen 🔐

### Ownership in 5 sentences

1. Every value in Rust has exactly one **owner**.
2. When I write `let b = a` or pass a String to a function, the value **moves**, and I can't use `a` anymore.
3. If I only want to use a value, I **borrow** it with `&` (read) or `&mut` (change), and the owner keeps it.
4. A **slice** (`&str`, `&[T]`) is a borrow of just a part of a String or Vec.
5. When the owner goes out of scope, the value is **dropped** right away, with no garbage collector.

### Part B: Unit converter refactor

- Added `ask(prompt: &str) -> String`, `ask_number(prompt: &str) -> f64` and `show(...)`.
- Each menu option went from 4 lines to 2. Refactoring = better code, same behavior.
- `ask` takes `&str` because it only **reads** the prompt.
- `ask` returns `String` because the typed text is **new**, created inside the function, so it needs an owner. A `&str` to it would dangle.
- Passing `prompt` from `ask_number` to `ask` many times is not a move: references are Copy.

### Part C: Exercism

- **Reverse String** ✅ `insert(0, c)` puts each char at the front. My mistake: I forgot to return `result` at the end (E0308: expected `String`, found `()`).
- **Pangram** ✅ My mistake: I returned `true` after finding ONE letter. One letter found proves nothing, but one letter missing proves it's not a pangram. Pattern: `return false` inside the loop, `true` after the loop.
- **Isogram**: skipped (out of time), to do later.
- Hardest: Pangram, because of the logic.

### Part D: Passgen 🔐

- Passgen now asks me for a password and checks its strength!
- `strength(&mine)`: `&String` turns into `&str` automatically, because `strength` takes `&str`.
- `Summer2024` → medium.

Every value has exactly one onwner.
When the owner goes out of scope, the value is drop.
let b = a; move ownership, so a can't be used.
& and &mut let me borrow a value without taking it.
A slice is a borrow of part of a String or a list.
every value in Rust has exactly one owner . and when the owner goes out of scope the valuse drop and memory freed automatically . move when change the owner and value has a new owner like let a =b , or a pass to a function . borrow the owner doesn't change and some variable use our value & and &mut . many reader or one writer both of them in the same time is forbbiden. slice is brrow some part of string or array.
A move changes the owner, like let a = b or passing to a function. After that, the old variable can't be used.

## Week 5 · Day 6: Practical + knowledge check 💪 (end of the ownership block 🎉)

### Part 1: Practical

- Wrote `longest_line(text: &str) -> &str` with `.lines()`.
- Wrote `words_longer_than(text: &str, n: usize) -> Vec<&str>` with `.split_whitespace()`.
- Both return slices that point INTO `text`, so no word is copied. The Vec only holds fat pointers (address + length).
- I count letters with `.chars().count()`, not `.len()`, because of UTF-8.
- Predict: if `text` is dropped inside `{ }` but `long_words` is used after, the code doesn't compile (E0597: `text` does not live long enough). The words would point to freed text.

### Part 2: Knowledge check: 4 🟡

1. `&s[1..4]` of "hello" is "ell", not "ello": the end number is not included. `t` is a fat pointer with no heap memory of its own.
2. Slice numbers count BYTES. `é` is 2 bytes, so `&s[0..2]` on "héllo" would cut it in half, and Rust panics.
3. `&String` is a borrow too! `&str` is better because it also accepts literals ("hi") and parts (`&s[2..5]`).
4. A lifetime belongs to a REFERENCE: how long it's valid. It can never outlive the data. A function can return `&str` only if it points into a parameter's data or a `'static` literal.

### Part 3: Passgen 🔐

- Each generated password now shows its strength.
- The trap: the print must come BEFORE `add_to_history`, because `add_to_history` takes `password: String` and moves it (E0382 otherwise). Use first, then move.

### In one sentence

I can now write functions that return slices, and I understand why Rust checks that the data lives long enough.

## Week 6 · Day 1: The wordstat project 📊

### What I built

- `wordstat`, a small version of the Unix tool `wc`. It reads `sample.txt` and reports lines, words, characters, bytes, the longest word and the average word length.
- Design rule: `main` OWNS the text (a `String`), and every analysis function only BORROWS it (`text: &str`). One owner, many readers. I passed `&text` six times and never lost it.

### Reading a file

- `fs::read_to_string("sample.txt")` asks the OS to open the file and gives the whole text as ONE owned `String`.
- It can fail (missing file), so I use `.expect(...)` for now. A missing file gives the OS's error code: `Os { code: 2, kind: NotFound }`.
- A relative path like "sample.txt" is looked up in the folder where I run `cargo run`, so the file goes next to `Cargo.toml`, not in `src/`.

### What I learned

- characters (65) < bytes (76): each Persian letter is 2 bytes and 🦀 is 4 bytes.
- `longest_word` returns a `&str` into the text. No copy, same as `longest_line` on Day 6.
- `0.0 / 0.0` is `NaN` (Not a Number), not a crash, so I check `words == 0` before dividing.
- `as f64` turns a `usize` into a decimal number. Without it, 7 / 2 = 3.

### My error: E0308 "expected `()`, found `usize`"

- I wrote `count_lines(&text)` as the last line of `main` with no `;`.
- In Rust, the last line without `;` is the RETURN value, but `main` returns nothing (`()`).
- Fix: print it with `println!("lines: {}", count_lines(&text));`. Just adding `;` compiles, but the number is thrown away.
- It's the opposite of my `reverse` error: there, the function promised a `String` but returned nothing.

## Week 6 · Day 2: Talking to the operating system 🖥️ + passgen length 🔐

### What the OS gives every program (the worker analogy)

- Arguments (`env::args()`): the instruction note.
- stdin (0): the in-tray. stdout (1, `println!`): the out-tray. stderr (2, `eprintln!`): the alarm for problems.
- Exit code: 0 = "done OK", not 0 = "there was a problem". I see it with `echo $?`.
- A running program is called a PROCESS. `process::exit(1)` stops it right now with exit code 1, like `process.exit(1)` in Node.js.

### Arguments

- `let args: Vec<String> = env::args().collect();` (like `process.argv` in Node).
- `args[0]` is the program itself. My arguments start at `args[1]`.
- `--` in `cargo run -- notes.txt` means "the words after this are for my program, not for cargo".
- `let path = args[1];` doesn't compile (E0507). A String owns heap data, so it would be a MOVE, and moving out of a Vec would leave a hole, so `args` would free it again later (double free). Fix: borrow it with `&args[1]`.
- Without an argument, `args[1]` panics: "index out of bounds". Check `args.len() > 1` first.

### wordstat

- Reads the file from the argument, or from stdin if there's none: `echo "hello brave new world" | cargo run`.
- `read_to_string` gives `Ok(text)` or `Err(problem)`, so I handle it with `match`, like `parse` in Week 2.
- The `>` experiment: `cargo run -- missing.txt > report.txt` still shows the error on the screen, because `eprintln!` goes to stderr and `>` only moves stdout.

### exit vs panic

- `process::exit(1)`: a planned stop ("the user did something wrong"), with my own friendly message.
- `panic!` / `.expect()`: "this is a bug", always exit code 101.

### Passgen 🔐

- `cargo run -- 24` makes 24-character passwords, and the default is 16.
- `abc`, `-5` (usize can't be negative!) and lengths under 4 print an error and exit with code 1.

## Week 6 · Day 3: Tests for wordstat 🧪 + clone review

### Why wordstat is easy to test

- Every analysis function takes `text: &str` and doesn't read files or print.
- So a test just gives it a string like "ab cdef", with no file needed. `main` does the file reading, and the functions do the thinking.
- That's the same "pure functions" rule as in my devlog CLAUDE.md.

### How to write a test

- One table row = one test: a NAME (like a small sentence), an INPUT, and the EXPECTED result.
- `#[cfg(test)] mod tests { use super::*; ... }` at the bottom of the file.
- `assert_eq!(function(input), expected);`
- `cargo test lines` runs only the tests with "lines" in their name.

### What surprised me

- "one\ntwo\n" has 2 lines: a newline at the end doesn't start a new line.
- "a\n\nb" has 3 lines: an empty line still counts.
- `longest_word("🦀🦀🦀 hello")` is "hello": we count chars (3 vs 5), not bytes (12 vs 5).
- For decimals, write `3.0`, not `3`. Decimals can be a tiny bit off (0.1 + 0.2 ≠ 0.3), but 6.0 / 2.0 is exact.

### Breaking it on purpose 🔨

- I changed `>` to `>=` in `longest_word`, and the tie test failed.
- `left` = what my function gave, `right` = what I expected.

### Clone review 🔍

- wordstat has 0 clones: `main` owns the text, and every function borrows it.

### Passgen tests 🔐

- I wrote 3 tests for `strength` (weak, medium, strong).
- My mistake: only the first function had `#[test]`. The others gave "never used" warnings and didn't run, so `cargo test` said "1 passed" instead of 3.
- Lesson: every test needs its own `#[test]`. Always check the NUMBER of passed tests, not just "ok".

## Week 6 · Day 4: Teach-back, ownership.md ✍️🧠

### What I did

- Wrote `ownership.md`: ownership, borrowing and slices explained for a TypeScript developer.
- First draft: about half right. The teach-back showed my gaps BEFORE Gate 2.

### My gaps (and what I learned)

1. I mixed up the ownership rules with the borrowing rule.
   - Ownership: one owner, only one at a time, dropped when the owner goes out of scope.
   - Borrowing: many `&` OR one `&mut`.
2. WHY the borrowing rule exists: `push` can move the Vec's data to a new place on the heap, so a `&v[0]` would point to freed memory.
3. I forgot the diagram: `r` points to `s` on the stack, and `t` (a slice) points to the `e` on the heap with length 3.
4. E0502 = a `&mut` while a `&` is still used later. Fix: reorder. Every error needs a FIX, not just the reason.
5. Why `"hello"` is `&str`: the text is inside the program's binary, so nobody owns it.

### Slices, explained with a book 📖

- `String` = a book I OWN (on the heap, it can grow).
- `&str` = a sticky note: "start HERE, read this many letters" (address + length). It doesn't copy anything, and it can't grow.
- `"hi"` = a sentence printed inside the binary. Nobody owns it, it lives as long as the program (`'static`), and `x` just borrows it.
- Memory has 3 places: program data (code + text in quotes), the stack (variables) and the heap (String/Vec contents).
- I saw it myself: `strings target/debug/wordstat | grep "wordstat ---"` finds my text inside the binary!

### Hardest section

- The diagram and the 4 errors with fixes. I'll practice them from memory before Gate 2.

## Week 6 · Day 5: Gate 2 🚪 PASSED ✅

### My result

| Box                        | Score                                    |
| -------------------------- | ---------------------------------------- |
| 1. Brown chapter 4 quizzes | 🟡 hard, my weak point (score: \_\_\_ %) |
| 2. Stack and heap drawing  | 🟡                                       |
| 3. Four errors + fixes     | ✅                                       |
| 4. wordstat check          | ✅                                       |
| 5. ownership.md            | ✅                                       |

1 weak box → Gate 2 passed! 🎉

### What went well

- I could draw the stack and heap with 2 frames (`main` + `add_all`), the moved `name`, and the slices `part` and `v`.
- I could explain E0382, E0499, E0502 and E0106 and fix each one.
- wordstat works on files and stdin, has tests, and has no clones.

### What I need to review

- The Brown quizzes were hard, and I was tired. Plan: 5 minutes of one quiz page at the start of each Block 7 session.

### Ownership in one sentence, after 3 weeks

Every value has one owner that frees it at the end, and everyone else can only borrow it: many readers OR one writer, and never longer than the owner lives.

## Block 7 · Day 1: Structs + methods 🧱 (hard day, but finished ✅)

### What I learned

- A **struct** groups related data with names (fields), like a form with boxes. It OWNS its fields.
- `#[derive(Debug)]` = "Rust, auto-write the printing recipe for my struct", so `{:?}` / `{:#?}` can print it.
- `{}` (Display) is for the user, `{:?}` (Debug) is for me, and `dbg!(&x)` is for hunting one bug, then I delete it.
- **Methods** live in `impl Book { }`. Their first parameter is `self`:
  - `&self` = read, `&mut self` = change, `self` = take ownership ("eat" it, which is rare)
- `Book::new(...)` has no `self`, so it's called with `::`, like `String::from`.
- `book.mark_read()` is a shortcut for `Book::mark_read(&mut book)`: Rust adds the `&mut` for me.
- You can't "eat" (`self`) something you only borrowed (`&mut self`): that's E0507.

### Passgen 🔐

- Added a `PasswordOptions` struct with a `charset()` method instead of `build_charset(true, true, true)`.
- I used the answers, because I didn't understand them yet. Next session, I'll rebuild it step by step.

### How I felt

- This was the hardest session so far: too many new things in one day.
- I felt stuck and scared that I can't learn Rust. But 3 weeks ago I felt the same about ownership, and now I passed Gate 2.
- Struggle = learning in progress.

### Plan

- Block 7 now goes slower: one topic per session.
- Next: a calm, guided session on structs (I type, step by step).

## Block 7 · Day 1b: Structs, calm and guided 🐾🔐

### Pet (I typed everything myself)

- `struct Pet { name: String, age: u32 }` is the form. `Pet { ... }` fills it in.
- `describe(&self) -> String`: READS the pet, with `format!` (like println!, but it gives back a String) and no `;`.
- `birthday(&mut self)`: CHANGES the pet (`self.age += 1;`).
- I got E0596 and fixed it MYSELF: a `&mut self` method needs `let mut luna`.
- `Pet::new(name: &str, age: u32)` makes a pet. No `self`, because there's no pet yet, so it's called with `::`.
- Why `name.to_string()` but just `age`? The number is simply copied (Copy). But `&str` is only borrowed ("looking at my notebook"), and the Pet must OWN its name, so `.to_string()` makes its own String.

### Passgen 🔐

- `PasswordOptions` is the same pattern as Pet!
- `self` = the whole form, and `self.use_upper` = one box.
- I wrote `PasswordOptions::new(length)` and `describe(&self)` myself.
- My mistake: I closed the function's `}` too early, so the struct was outside the function. `cargo fmt` helps me see the structure.

### How I feel

Yesterday I was scared I couldn't learn this. Today I wrote structs twice, by myself 💛

## Week 7 · Day 2: Enums + Option + match 🚦 (I love Rust! 🦀)

### Struct vs enum

- Struct = this AND this (a pet has a name AND an age).
- Enum = this OR this (a light is Red OR Yellow OR Green, only one at a time).
- Variants can carry data: `IpAddr::V4(127, 0, 0, 1)`, `Message::Write(String)`.

### match

- A sorting machine: `pattern => result`, checked from top to bottom.
- It must cover EVERY choice, or I get E0004. `_` = "everything else".
- `Some(x)` / `Quarter(state)` OPENS the variant and gives me the data inside.
- Ownership: `match opt { Some(s) => ... }` MOVES the String out (E0382). Use `match &opt` to only borrow.

### Option: Rust has no null

- `Option<T>` = a box: `Some(value)` or `None` (empty).
- An `Option<i8>` is NOT an `i8`: `5 + Some(3)` doesn't compile. I must open the box first, so a "null crash" can't happen by accident.
- `Some(...)` = "put this inside the box".

### Traffic light 🚦

- `impl Light` with `action(&self)` and `next(&self) -> Light`.
- A loop of `light = light.next()` gives Red → Green → Yellow → Red: a STATE MACHINE.
- `parse_light("blue")` gives `None`.

### My mistakes

- `fn action(light: &self)` ❌: a method's first parameter must be exactly `&self`, with no name before it.
- `action(&green)` after moving it into `impl` ❌ (E0425). Now it's `green.action()`.
- Prediction 2: E0599, not E0004. A box (Option) doesn't have the methods of what's inside.
- `strength(&mine.lable())` ❌ → `strength(&mine).label()`: label goes on the RESULT of strength.

### Passgen 🔐

- `strength` now returns a `Strength` enum (Weak/Medium/Strong) instead of text, so typos can't compile.
- `label()` is the translator from enum to text, because `{}` can't print my own type (no Display recipe yet, that's Block 11).
- A method = asking the value a question: `light.action()`, `strength.label()`, `pet.describe()`.
- `args.get(1)` gives an Option: `Some(text)` if there's an argument, `None` if not (no crash!).

## Week 7 · Day 3: if let + let ... else + mini calculator 🧮

### if let vs let ... else

- Both open an `Option`. The difference is what happens with `None`.
- `if let Some(x) = opt { ... }` = "IF there's a value, do something extra". `None`? Skip it and continue. No `return` needed.
- `let Some(x) = opt else { return ...; };` = "I NEED this value, or I leave". The `else` MUST leave (`return` / `continue` / `break`), or I get E0308 (else does not diverge).
- With `if let`, `x` only lives inside the `{ }` (E0425 outside). With `let ... else`, `x` lives in the rest of the function.
- My rule: "Can my code continue without this value?" Yes → `if let`. No → `let ... else`.
- `if let` is not exhaustive, so no E0004.
- `opt.unwrap_or(default)` = the value or a default, like `??` in TypeScript.

### Mini calculator 🧮

- A `Command` enum with data: `Add(i32)`, `Sub(i32)`, `Show`, `Quit`.
- `split_whitespace().next()` gives `Option<&str>`: the next word, or `None` when there are no words left.
- `parse_number`: `let ... else` for a missing word, then `match text.parse::<i32>()` with `Ok(n) => Some(n)` and `Err(_) => None`.
- `loop` lets me type many commands. `break` (quit) is the only way out.
- `continue` is only for unknown commands: it skips the `match` and goes back to ask again.
- `#[derive(PartialEq)]` = "Rust, write the `==` for me". `assert_eq!` needs it (E0369 without it).

### My mistakes

- `ok (n) -> Some(n)` ❌ → `Ok(n) => Some(n),`: capital `Ok`, `=>` in a match (`->` is only for return types), and a comma after each arm.
- I left the TODO arms as comments in `main`'s match → E0004 (`Sub`, `Show`, `Quit` not covered). The compiler listed exactly what was missing!
- That also gave an `unreachable_code` warning: without `Quit => break`, nothing could leave the loop, so "Bye!" could never run.

### Passgen 🔐

- `cargo run -- 20 --no-symbols`: `if let Some(flag) = args.get(2)`, because the flag is OPTIONAL. No flag? Nothing to do.
- `let mut options`, because I change a field (E0594 without `mut`).

## Week 7 · Day 4: Practical + knowledge check 💪 (end of Week 7)

### Quiz (closed book): ✅ 3 · 🟡 4 · ❌ 3

- ✅ `&self` / `&mut self` / `self`, the `if let` vs `let ... else` rule, `birthday(&self)` → E0594.
- ❌ E0004 (= a `match` forgot a choice), what an `if let` loop prints (`None` is skipped), `match opt` + `println!(opt)` → E0382 (a MOVE, not a `mut` problem → `match &opt`).
- I made cards for every 🟡 and ❌.

### What is `self`?

- `self` = the value BEFORE THE DOT, like `this` in TypeScript. `luna.birthday()` → self is luna.
- `Age::new(30)` has only a TYPE before `::`, and no value exists yet → `new` has NO `self`. It CREATES; methods ASK.
- `Some(Age { years })` = 1. build the `Age`, 2. put it in the box. `Some(years)` puts only a number in the box.

### Temperature 🌡️

- A validating constructor: `new` returns `Option<Temperature>`, and `None` below -273.15. A wrong temperature can never exist.
- `let ... else` works with `Result` too: `let Ok(c) = text.parse::<f64>() else { ... };`
- `9.0` not `9`: Rust doesn't mix `f64` and integers (E0277).

### Door state machine 🚪

- `match (self, action)` checks TWO things at once. The `match` IS the table.
- `door = new_door;` replaces the old state with the new one.

### My mistakes

- `Age` from memory: `fn new(&self)`, `Some(years)`, `Option<age>`, a missing `}`, and an `if` without `else` (E0317) → `self.years >= 18` is already a bool.
- Door: the loop's `}` closed too early → `line` and `action` "not found" (E0425). A variable only lives inside its `{ }`.
- 3rd brace problem → run `cargo fmt` often to SEE where blocks end.

### Review

- Weak spots from my self-rating: `new`, update syntax, enums with data.
- `..other` = `...spread` in TS (2 dots, goes last). String fields MOVE.
- An enum with data = a discriminated union in TS. The data comes out only with `match` / `if let`.

🎉 Week 7 done!

## Week 8 · Day 1: Modules + HashMap 📦🗂️

### Package vs crate

- Package = the project folder with `Cargo.toml`. Crate = one thing the compiler builds.
- Binary crate (`src/main.rs`) = a program I run. Library crate (`src/lib.rs`) = code for other code (like `rand`).
- With both files, there are 2 SEPARATE crates: `cargo build` makes `libpassgen.rlib` (library) + `passgen` (program).
- `main.rs` uses the library by the package NAME from `Cargo.toml`: `use passgen::generate;` (not `crate::`, which means main.rs's own code).
- Never write `mod lib;` in main.rs!

### Modules

- `mod name { }` = a folder for code. The modules make a tree, and the root is `crate`.
- Everything is PRIVATE by default. `pub` = `export`. Every step on the path must be visible.
- `pub struct` → the fields stay private (each needs its own `pub`). `pub enum` → all variants are public.
- Paths: absolute `crate::a::b`, relative `a::b`, `super::` = the parent (like `..`). `use super::*` in tests!
- `use` = a shortcut (import). `use std::{env, io};` = nested. `as` = rename. `pub use` = share the shortcut. `*` = everything.
- `mod greetings;` (with `;`) loads `src/greetings.rs`. A child module goes in a folder: `src/front_of_house/hosting.rs`.
- `mod` adds a file to the tree. `use` only makes a shortcut. A file without `mod` is ignored.

### What I built

- `modules_demo`: a module inline, then moved to `greetings.rs`. E0603 (private function/module), E0451 (private field).
- `wordstat` split: `lib.rs` = the brain (pure functions + tests), `main.rs` = the face (args, files, printing).
- passgen split: the engine in `lib.rs`, the terminal app in `main.rs`. `build_charset` / `add_chars` stay PRIVATE helpers. Later the web backend will reuse the same engine.

### HashMap

- Labelled drawers: key → value (like `Map` in TS). Needs `use std::collections::HashMap;`.
- `insert` (the same key replaces), `get` → `Option<&V>`, `len`. The order is RANDOM.
- Counting, the long way: `let old = map.get(w).copied().unwrap_or(0); map.insert(w, old + 1);`
- Counting, the short way: `let count = map.entry(w).or_insert(0); *count += 1;`
  - `count` = an ARROW to the number inside the map (`&mut`). `*count` = follow the arrow.

### Ownership in HashMap

- A `String` key MOVES into the map (E0382 if I use it after).
- `count` is a mutable borrow of the map: using `map` before `*count += 1` → E0502 (one `&mut` OR many `&`).
- `let mut map`, because `entry` can add a drawer.

### Where I got stuck

- I thought Step 1 was something to code. It was only reading.
- The `entry` + `*count` pattern: the long way helped me understand it.

## Week 8 · Day 2: tasks CLI, part 1 📝 (design + model + commands)

### Design first

- I wrote a DESIGN.md: what it does, commands, types, modules, "not in version 1".
- Key decision: Status is an ENUM (Todo / Done), not `done: bool`. Booleans can contradict each other, an enum can't.
- Find one item by its ID, not its title (titles can repeat). Each command is ONE word.
- Fixing a design is cheap. Fixing code later is expensive.
- 3 questions for a design: What does the user DO? What can CHANGE (→ enum)? How do I find ONE item (→ id)?

### Structure

- lib.rs: `pub mod command; pub mod model;`
- model.rs = the data (Priority, Status, Task, TaskList)
- command.rs = text → Command (parse_command)
- main.rs = the face (loop, ask, print)
- `crate::` is like "my": in the library it means the library, in main.rs it means main.rs. main.rs reaches the library by its NAME: `use tasks::model::TaskList;`

### New tools

- `"high" | "h" =>` = one match arm for several patterns.
- `text.split_once(' ')` → `Some((before, after))` or `None`.
- TaskList fields are PRIVATE (only methods change them), with a getter `tasks(&self) -> &[Task]`.
- `label(&self)` = enum → text, with `match self`. `&self` = a borrow of the value before the dot (like `this`).
- No lazy `_` in `match command`, so a new command → E0004 shows me every place to update.

### Repo

- tasks now has its own GitHub repo: cli-task-manager. The package name stays `tasks`.

## Week 8 · Day 3: Memory and files

- A String or Vec is always 24 bytes on the stack: pointer, length, capacity. The data is on the heap.
- A Box is 8 bytes, because it is only an address.
- Option<Box<T>> is free, because a Box is never at address 0. Option<u32> needs extra space, because 0 is a real number.
- `match &title` looks inside. `match title` takes the String out.
- unwrap() takes self, so I can't call it on a borrowed Option<String>.
- fs::write creates the file or replaces everything in it.
- to_text and from_text must use the same format. Even one space matters!
- Ownership Inventory #1: 4/6.
- Still difficult: working with files, and writing signatures by myself.

## Week 8 · Day 4: Gate 3 and the library

**What I built:** a small library with books, members and loans. I designed the types myself: `Book`, `Member`, `Library` and `enum BookStatus`.

**What I learned**

- Many `is_...` booleans can contradict each other. One enum is always exactly one state.
- Data that exists only in one state goes inside that variant: `Borrowed { member_id, due_day }`.
- A signature is the first line of a function: what goes in, what comes out. It's easier if I write the call first: `library.borrow_book(1, 10, 100)`.
- `Option<u32>` is a promise: every exit returns `Some(number)` or `None`.
- `for x in list` eats the list. `for x in &list` only looks.
- I can't change a list while a loop reads it. First collect, then change.
- `..` skips the fields I don't need. `*` follows the arrow to the value.
- A function with `self` must be directly inside `impl`, not inside another function.

**Gate 3 scores**

- `tasks`: ✅
- Impossible states: 🟡 (with help)
- Ownership Inventory #2: ❌ 1/6
- Library: 🟡 (with help)
- `Option<Box<T>>`: not done yet

**Still difficult:** designing functions alone, and the quiz question "what would break in memory?"

**Next:** Week 9, errors. 15 minutes of quiz questions and signatures at the start of every session.

## Week 9 · Day 1: panic!, Result and ?

**What I learned**

- `panic!` is for bugs. `Result` is for problems that normally happen, like a missing file.
- `Option` says "no". `Result` says "no, because ...".
- `?` opens the box, or leaves the function and gives the error to the caller.
- `?` leaves the function. `unwrap()` stops the whole program.
- `let Some(x) = ...` and `?` both open the box, so I use only one of them.
- `.ok()` turns a `Result` into an `Option`. I need it when my function returns an `Option`.
- `format!` gives me a `String`. `println!` only shows it.
- `*t` follows the arrow to the value.
- I can't change a list while a loop reads it. Looping over positions (`0..v.len()`) is fine.

**What I did**

- `tasks`: the `let ... else` blocks became `?`. All tests still pass.
- Library: `borrow_book` returns `Result<u32, String>` and tells the reason.
- One quiz question from Inventory #2 (`remove_zeros`): correct, and I understand why.

**Still difficult:** when I need `.ok()` before `?`.

**Next:** Day 2, my own error types.

## Week 9 · Day 2: My own error types

**What I learned**

- `panic!` or `Result`? I ask: can this happen even if my code is perfect? Yes → `Result`. Only if I made a mistake in the code → `panic!`.
- An error enum is better than a `String`, because the program can `match` on it. My library can say "come back after day 114".
- When I define an enum I write a type, `NoSuchBook(u32)`. When I use it I write a value, `NoSuchBook(9)`.
- `Display` makes a text from my error. `From` packs another error into my error.
- `?` calls `From` for me before it leaves the function. Wrong type in, right type out.

**What I built**

- `LoanError` in `library_loans`, with `Display`, and tests that check the right reason.

**What was hard**

- I mixed up `Display` and `From`. `from` has no `&self`, because the `AgeError` doesn't exist yet.
- One extra `}` in `borrow_book` gave an error at the end of the file.

**Next:** Day 3, `thiserror` and `anyhow`

## Week 9 · Day 3: thiserror and anyhow

**What I learned**
- `thiserror` writes the code that I wrote by hand yesterday. `#[error("...")]` = `Display` (how the error speaks). `#[from]` = `From` (how another error gets in).
- `{0}` is the first thing inside the variant. With names I write `{due_day}`.
- `thiserror` when other code gets the error, `anyhow` when a person reads it.
- `.ok()` throws the reason away (`Result` → `Option`). `.ok_or(reason)` gives one (`Option` → `Result`).
- `?` works in `main` only if `main` returns a `Result`.

**What I built**
- `LoanError` with `thiserror`: less code, and the same tests pass.
- `StoreError` in `tasks`. Now it says "line 3 is damaged".

**What was hard**
- I forgot `#[from]`. Without it, `?` can't convert the error, even if the value is fine.
- When many tests fail with the same message, I look at the function first.
- I deleted `main.rs`. Next time: `git restore src/main.rs`.

**Next:** Day 4, practice and Ownership Inventory #2 again