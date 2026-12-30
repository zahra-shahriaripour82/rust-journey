- Q: What does `rustc` produce? A: a native exectue prgram
- Q: Why does `println!` have a `!`? A: it's a macro
- Q: Why can a Rust binary run on a machine without Rust installed? A: ...
- Q: Why can a Rust binary run without Rust installed?
  A: Compiled ahead of time to machine code + std library copied into the file + no runtime/GC.
  Needs only: same OS, same CPU, system libc.

## Week 1 Day 2

- Q: cargo check vs cargo build vs cargo build --release?
  A: check = only finds errors, no program (fastest). build = debug program in target/debug.
  --release = optimized, much faster program in target/release.

- Q: Why is a release build so much faster than debug?
  A: The optimizer rewrites the code (registers, loop unrolling, SIMD) and removes
  overflow checks. Debug keeps code simple for debugging.

- Q: Shadowing vs mut: what's the difference?
  A: mut = change the SAME variable, type can't change.
  Shadowing (let again) = a NEW variable with the same name, type CAN change.

  ## Week 1 Day 3

- Q: What does 250u8 + 10 give with checked_add, wrapping_add and saturating_add?
  A:checked_add gives None (close!). Rust has no null. “No value” is written None, and you’ll see why that’s safer in Week 7.
  wrapping_add gives 4, not 0. Count on the u8 “clock” of 256 values: 250 → 251, 252, 253, 254, 255 (5 steps), then wrap to 0, 1, 2, 3, 4 (5 more steps). The quick way: 260 − 256 = 4.
  saturating_add gives 255 ✅
- Q:What does 300 as u8 give, and why?
  A:A u8 only has room for 8 bits (0 to 255). as doesn’t check, it just keeps the lowest 8 bits and drops the rest, which is the same as 300 − 256 = 44. No error, no warning. That’s why as is dangerous when the value might not fit.
- Q:Stack or heap: where does the 5 in Box::new(5) live? Which one is cleaned up automatically?
  A:The 5 lives on the heap ✅
  The Box itself (the pointer, the address of the 5) lives on the stack. So a Box is like a note on the stack saying “your 5 is over there in the heap”.
  The stack is cleaned up automatically

## Week 1 Day 4

- Q: `mut` vs `&mut`: when do I use each?
  A: mut = I change my own variable (counter += 1).
  &mut = another function must change my variable (read_line(&mut guess)).

- Q: `rand = "0.8.5"` in Cargo.toml: which versions can Cargo use?
  A: >= 0.8.5 and < 0.9.0. Before 1.0, the middle number is the "breaking" one.

- Q: Cargo.toml vs Cargo.lock?
  A: Cargo.toml = what I asked for (a range). Cargo.lock = exact versions used.
  Commit Cargo.lock for programs.

- Q: Why `.trim()` before `.parse()`?
  A: read_line keeps the Enter key ("50\n"), and "50\n" is not a valid number.

  ## Week 1 Day 5

- Q: Expression vs statement? What does `;` do?
  A: Expression = gives a value (a + b). Statement = does something, no value (let x = 5;).
  `;` throws the value away. No `;` on the last line = the return value.

- Q: Why must function signatures have types, when `let` doesn't need them?
  A: The signature is a contract: you can understand and check a function by
  reading one line, without reading its body or its callers.

- Q: Why is `135 / 10` equal to 13, and how do I get 13.5?
  A: i32 / i32 = integer division (drops decimals). Use `sum as f64 / 10.0`.

- Q: Tuple vs array?
  A: Tuple = different types, fixed size, t.0 / t.1. Array = same type,
  fixed size [i32; 10], a[0]. Both live on the stack.

- Q : What does rustc produce, and why can it run on a computer without Rust installed?
  A:it was compiled ahead of time (nothing is left to translate),
  the standard library parts you use are copied into the file,
  there’s no runtime or garbage collector needed.

## Week 1 Day 6: quiz review (🟡 and ❌)

- Q: Why can a Rust binary run without Rust installed? (3 reasons)
  A: 1) Compiled ahead of time to machine code. 2) The std library parts are copied
  into the file. 3) No runtime or garbage collector needed.

- Q: cargo build vs cargo build --release?
  A: build = DEBUG program: compiles fast, runs slow, for development.
  --release = OPTIMIZED program: compiles slow, runs fast, for production.

- Q: Why is release so much faster?
  A: The optimizer rewrites the code (registers, loop unrolling, SIMD)
  and release removes the overflow checks on every +.

- Q: 250u8.saturating_add(10)?
  A: 255. Saturating = stops at the limit (a full glass of water).

- Q: Integer overflow in debug vs release?
  A: Debug = panic (crash with an error). Release = silent wrap-around (wrong number).
  Debug checks every + to find bugs; release skips the checks for speed.

- Q: 300 as u8? Why?
  A: 44. `as` keeps only the lowest 8 bits = 300 - 256. No error, no warning!

- Q: The 4 memory regions? Where do a local i32 and Box::new(5) live?
  A: Code, Static, Stack, Heap. Local i32 → stack. The 5 in a Box → heap
  (the Box pointer itself → stack).

- Q: mut vs shadowing: the difference?
  A: mut = same variable, type can't change.
  Shadowing (let again) = new variable, same name, type CAN change.

- Q: rand = "0.8.5": which versions can Cargo use?
  A: >= 0.8.5 and < 0.9.0. "Same middle number = safe." Before 1.0, the middle
  number means breaking changes (rand 0.10 broke the Book's code).

- Q: Why are indexes usize, not i32?
  A: usize = the size of a memory address, so it can index any position.
  And an index can never be negative.

- Q: arr[10] on a 5-element array: Rust vs C?
  A: Rust checks and panics ("index out of bounds"). C silently reads other
  memory → buffer overflow, a big security hole.

  ## Week 2 Day 1

- Q: What is a stack frame? When is it created and removed?
  A: A block of stack memory for one function call's local variables.
  Created when the function is called, removed when it returns.

- Q: Stack vs heap: speed, size, and how long data lives?
  A: Stack = very fast, small (~8 MB), data dies when the function returns.
  Heap = slower, huge, data lives until someone frees it.

- Q: 3 reasons data goes on the heap?
  A: 1) Size unknown at compile time (user input, growing list). 2) Data must outlive the function. 3) Data is too big for the stack.

- Q: The 5 classic memory bugs?
  A: Leak (never freed), double free (freed twice), use after free (used after
  freeing), dangling pointer (points to freed memory), buffer overflow
  (reads/writes past the end). Hotel 🏨: no check-out, check out twice,
  re-enter the room after checking out, key to a torn-down room, walking
  into the wrong rooms.

- Q: What does a garbage collector cost?
  A: Pauses, extra memory, and no control over WHEN memory is freed.
  - Q: Why does Rust refuse `fn dangle() -> &i32 { let x = 5; &x }`?
    A: x lives in dangle's stack frame. When dangle returns, the frame is removed,
    so &x would point to memory that doesn't exist (a dangling pointer).
    Rust catches this at COMPILE time; C doesn't.

    ## Week 2 Day 2

- Q: Compiler vs Clippy: what does each check?
  A: Compiler = is the code CORRECT? Clippy = is it GOOD, idiomatic Rust?
  Run `cargo clippy` before every commit.

- Q: What does dbg!(x _ 2) print and return?
  A: Prints file:line, the code, and its value (to stderr).
  Returns the value, so `let y = dbg!(x _ 2);` still works.

- Q: for i in 0..numbers.len() vs for n in numbers?
  A: First: i = positions (0, 1, 2...), use numbers[i]. Second: n = the values
  directly. The second can't go out of bounds or be off by one.

- Q: Step Over vs Step Into vs Step Out?
  A: Over (F10) = run this line. Into (F11) = go inside the called function.
  Out (Shift+F11) = finish this function, back to the caller.

## Week 2 Day 3

- Q: String vs &str (simple version)?
  A: String = owned, growable text on the heap (my notebook 📓).
  &str = a read-only view of text (a photo of a page 👀). "hello" in code is a &str.

- Q: Why `match choice.as_str()` and not `match choice`?
  A: match needs the same type on both sides. choice is a String, "1" is a &str.
  .as_str() gives a &str view of the String.

- Q: Why does read_line() return input.trim().to_string() and not just input.trim()?
  A: trim() gives a view into `input`, a local variable that dies when the function
  ends → it would dangle. to_string() makes an owned copy that can be returned.

- Q: What are stdin, stdout, stderr?
  A: The 3 channels every program gets: input (keyboard), output (println!),
  errors (eprintln!, dbg!).

- Q: Same variable name in two different functions: is it shadowing?
  A: No. Each function has its own stack frame and its own variables.
  Shadowing = a second `let` with the same name in the SAME function.

- Q: match vs if: when to use each?
  A: match = compare ONE value with patterns ("1", Ordering::Less...), runs ONE branch.
  if = check true/false conditions; several separate ifs can ALL run.

- Q: println! vs returning a String?
  A: println! shows text on screen and gives back nothing.
  A function `-> String` must return the text (last expression, no ;).

       ## Week 3 day 1

       Q: What does let b = a; do when a is a Box? A: It moves ownership to b. Only the pointer is copied, the heap data isn't. a can't be used anymore.

      Q: Why can't I use a after a move? A: Otherwise two variables would own the same heap data. Both would free it, which is a double free (or a use after free).
      Q: Is passing a Box to a function a move? A: Yes. The parameter becomes the owner and frees it when the function ends.
      Q: Why is let y = x; OK for an i32? A: i32 is a Copy type: it lives only on the stack, so Rust copies it.
      Q: Can I free memory myself in Rust? A: No. The owner frees it automatically when it goes out of scope, exactly once.
      Q: Error E0382? A: "use of moved value". You used a variable after its value moved away.

## Week 3 · Day 2

Q: When is a value dropped?
A: When its owner goes out of scope (at the closing `}`). Exactly once.

Q: Box deallocation principle (fully correct)?
A: If a variable OWNS a box, Rust frees the box when that variable's frame is removed.

Q: Why is a String moved, not copied?
A: Its letters are on the heap. Copying only the pointer would give 2 owners, and that means a double free.

Q: Shallow copy vs deep copy?
A: Shallow copies only the pointer (`let b = a;`). Deep copies the heap data too (`.clone()`).

Q: Why isn't clone automatic?
A: It can be slow and use a lot of memory, so Rust makes you write it.

Q: What happens to `first` after `add_suffix(first)` and `push_str`?
A: It points to freed memory (dangling). Rust forbids using it.

Q: "value moved here, in previous iteration of loop"?
A: I moved a value inside a loop, so the 2nd time around it's gone. Fix: `.clone()` (or borrowing next week).

Q: E0425 "cannot find value"?
A: The variable is used outside its scope.

## Week 3 . Day 3

Q: Which types are Copy? A: Simple stack-only types: integers, floats, bool, char, and tuples/arrays made only of those.
Q: Easy test for Copy vs move? A: Does it own heap memory? If yes, it moves. If no, it's usually Copy.
Q: Why can't String be Copy? A: A bitwise copy would make 2 owners of 1 heap buffer, and that's a double free.
Q: Is (i32, String) Copy? A: No. One non-Copy part makes the whole tuple move.
Q: What does impl Drop do? A: It runs your code automatically when the value is freed.
Q: Drop order at the end of a scope? A: Reverse order of creation (last made, first dropped).
Q: What happens to the old value when you assign a = new_value? A: The old value is dropped immediately.
Q: let b = a; then the end of main: how many drops? A: One, only by the owner b.

## Week 3 . Day 4

Q: Passing a String to a function is like…? A: let parameter = argument;, which is a move. (An i32 is copied.)
Q: How does a function give ownership back? A: By returning the value. Returning moves it out to the caller.
Q: How do I return a value and an answer? A: With a tuple: -> (String, usize) and (s, len), then unpack it with let (s, len) = f(s);
Q: Why isn't a returned value dropped when the function ends? A: Ownership moved out to the caller before the end.
Q: Why is "give it back" clumsy? A: Bigger return types, unpacking every time, and it's easy to forget. Borrowing (&) fixes it next week.
Q: What does .chars() do? A: It goes through a String one char at a time.

## Week 3 · Day 5: quiz mistakes

Q: Is having a pointer to freed memory undefined behavior?
A: No. USING it (reading or freeing it) is UB. Just having it is safe.

Q: "hello" + push_str(" world") prints?
A: `hello world`, with ONE space (it's inside " world"). Read the strings carefully!

Q: `if false { s2 = s; }` then `println!("{}", s);`: does it compile?
A: No. Rust assumes any `if` MIGHT run, so `s` MIGHT be moved.

Q: How do I check if a snippet would cause UB?
A: Ask: is memory freed twice (double free), or read after it's freed (use after free)?

Q: `let b2 = b; println!("{}", b); move_a_box(b2);`: UB?
A: Not UB (b is read before anything is freed), but Rust still rejects it. Rust is stricter than needed, to stay simple and safe.

Q: When is a box freed after `move_a_box(b)`?
A: When `move_a_box` ends, because its parameter owned the box.

## Week 4 . Day 1

Q: What is a reference? A: A pointer that does NOT own the data. Created with &x. When it goes away, nothing is freed.
Q: Move vs borrow? A: A move gives ownership away. A borrow (&) only lends it, so the owner keeps it.
Q: What does \*r do? A: It follows the pointer to the data (dereference). Rust often adds it for you.
Q: Aliasing XOR mutation? A: Data can be reached by many names OR changed, but not both at the same time.
Q: Why is let num = &v[2]; v.push(4); use num unsafe? A: push may move v's data and free the old memory, so num would point to freed memory (use after free).
Q: What do R, W, O mean? A: Read, Write, Own (move or drop).
Q: What happens to v when I create &v[2]? A: v loses W and O until the reference's last use. Then it gets them back.
Q: Error E0502? A: "cannot borrow as mutable because it is also borrowed as immutable": you tried to change something while a reference to it is still in use.

## Week 4 . Day 2

Q: & vs &mut? A: & = read only, and many can exist at once. &mut = read and change, and only one at a time, with no & alongside.
Q: While &mut x is in use, what can x do? A: Nothing. x loses R, W and O until the &mut's last use.
Q: E0499? A: "cannot borrow as mutable more than once at a time": two &mut alive together.
Q: "Data must outlive its references" means? A: A reference can't live longer than the value it points to. Otherwise it would dangle.
Q: Can a function return a reference to its own local variable? A: No. The local is dropped when the function ends. Return the value itself (a move).
Q: Which borrow should a function take? A: The weakest that works: & if it only reads, &mut if it changes, and ownership only if it must keep the value.

## Week 4 . Day 3

Q: What happens when you push to a full Vec (len == cap)? A: It gets a bigger heap space, copies the items, and frees the old space. The data may MOVE.
Q: Why is let first = &v[0]; v.push(4); use first forbidden? A: push may move the data and free the old place, so first would point to freed memory (use after free).
Q: Does push ALWAYS move the data? A: No, only sometimes. Rust can't know, so it forbids the combination always.
Q: What is an alias? A: A second way to reach the same data (like a reference).
Q: Aliasing XOR mutation protects against…? A: References pointing to memory that was changed, moved or freed.
Q: Two fixes for E0502? A: (1) Copy the value instead of borrowing (let first = v[0];). (2) Finish using the reference before the change (move the line).
Q: len vs capacity? A: len = items now. capacity = items that fit before the Vec must grow.

## Week 4 - Day 4

Q: My 3 questions for an ownership error? A: (1) What does the error say? (2) What would go wrong in memory? (3) What do I actually want? Then pick the fix.
Q: E0596? A: "cannot borrow as mutable, behind a & reference": you're trying to change through a read-only reference. Use &mut.
Q: E0507? A: "cannot move out of index": you can't take a non-Copy item out of a Vec by index. Borrow it (&v[0]) or clone it.
Q: Fix for returning & to a local? A: Return the owned value instead.
Q: When is .clone() OK? A: When you really need a separate copy, and the data is small or the copy is needed for a long time.
Q: Safe program, but Rust rejects it? A: It happens. Rust is careful and sometimes stricter than needed (for example, borrowing two different array elements). There are special tools for those cases (later).

## Week 4 - Day 5

Q: Rule of thumb for parameters? A: Start with &. Use &mut if it must change. Take ownership only if it must keep or use up the value.
Q: What does an into\_ function name usually mean? A: It takes ownership and turns the value into something else. Your value is gone afterwards.
Q: Why return Option<i32> from into_largest? A: An empty list has no largest number, so the result is None.
Q: Why does add_to_history take String, not &String? A: The history must keep the password after the loop round ends. A reference would dangle.
Q: move_semantics4 fix? A: Reorder so the first &mut is finished before the second one is created.

## Week 4 - Day 6

Q: Why does for i in 0..v.len() with v.remove(i) crash? A: The range is calculated once at the start, but the list gets shorter, so the index goes out of bounds.
Q: Why can removing items skip one? A: After remove(i), the next item slides into position i. If I still do i += 1, I skip it.
Q: New list vs in place? A: New list (&Vec → Vec) keeps the original. In place (&mut Vec) changes it and saves memory.
Q: The two borrowing rules? A: (1) Many & OR one &mut. (2) References must not outlive their data.
Q: Three fixes for E0502? A: Reorder, copy/clone, restructure (e.g. keep an index instead of a reference).
Q: The two borrowing rules?
A: (1) Many & OR one &mut, never both at once. (2) A reference must not outlive its data.

Q: &v[0] + v.push(): which bug would happen?
A: Use after free (the reference READS freed memory). Not double free (that's freeing twice).

Q: How does Rust prevent dangling references?
A: The compiler checks that data outlives all its references, at compile time.

Q: Three fixes for E0502?
A: Reorder, copy/clone, restructure (e.g. keep an index instead of a reference).

## Week 5 - Day 1

Q: What is a slice? A: A reference to a PART of a String/Vec/array. No copy is made.
Q: What's inside a slice? A: An address + a length. It's a "fat pointer" (16 bytes instead of 8).
Q: What does &s[2..5] give? A: Bytes 2, 3 and 4 (5 is not included).
Q: Type of "hello"? A: &str: a slice pointing into the compiled program. It lives forever ('static).
Q: &str vs &String as a parameter? A: &str accepts more (&String, literals, parts), so prefer &str. Same for &[T] vs &Vec<T>.
Q: Can I change a String while a slice of it is in use? A: No (E0502). The slice borrows the String.
Q: Why check n >= v.len() in last_n? A: v.len() - n on usize can't go below 0, so it would panic with overflow.

## Week 5 - Day 2-3

Q: String vs &str? A: String owns its text on the heap and can grow. &str is a borrowed, read-only view.
Q: s.len() vs s.chars().count()? A: len counts bytes, chars().count() counts characters.
Q: How many bytes is é? س? 🦀? A: 2, 2, 4.
Q: Why is s[0] not allowed? A: Byte 0 might be only part of a letter, so Rust refuses.
Q: Best way to join strings? A: format!("{}{}", a, b): it doesn't take ownership.
Q: When can a function return a reference? A: When it points to a parameter's data or to 'static text. Never to a local variable.
Q: E0515? A: "cannot return reference to local variable". The local is dropped at the end of the function. Return an owned value instead.
Q: Why does strength return &'static str? A: It returns text in quotes, which lives forever, so a reference is safe.

## Week 5 - Day4-5

Q: Ownership vs garbage collection? A: A GC cleans up "later" in the background. Rust frees the value exactly when its one owner goes out of scope.
Q: What is refactoring? A: Improving code without changing what it does. Tests prove nothing broke.
Q: Why does ask(prompt: &str) -> String take &str but return String? A: It only reads the prompt (so it borrows), but the input is new text, so it needs an owner.
Q: Is passing a &str twice a move? A: No. References are Copy, so you can pass them again and again.
Q: Why does reverse work on Persian text? A: It goes by .chars(), not bytes, so it never cuts a letter in half.

## Week 5 - Day 6

Q: What do .lines() and .split_whitespace() give? A: &str slices into the original text, one line or word at a time. No copies.
Q: Why can words_longer_than return Vec<&str>? A: The slices point into text, a parameter, so they're valid as long as text is.
Q: Why does &"héllo"[0..2] panic? A: Slices use byte positions, and é is 2 bytes. Index 2 would cut it in half.
Q: What is a lifetime? A: How long a reference is valid. It can never be longer than the data it points to.
Q: I need to print a String and then move it. What order? A: Use it (borrow) first, then move it. After a move, the old variable can't be used.

## Week 6 Day 1

Q: What does fs::read_to_string("a.txt") return? A: The whole file as one owned String (if it works). It can fail, so we use .expect(...) for now.
Q: Where does a relative path like "sample.txt" look? A: In the folder where the program runs (the project folder with cargo run).
Q: What's 0.0 / 0.0 in Rust? A: NaN (Not a Number), not a crash. Check for zero before dividing.
Q: Why does 7 / 2 give 3? A: Whole numbers drop the decimal part. Use 7 as f64 / 2 as f64 to get 3.5.
Q: wordstat's design rule? A: main owns the String; every analysis function borrows it as &str.
Q :Why "expected (), found usize" in main? → The last line had no ;, so Rust read it as a return value, but main returns nothing.

## Week 6 Day 2

Q: What are stdin, stdout and stderr? A: 3 text channels the OS opens for every program: input (0), normal output (1), errors (2).
Q: Why print errors with eprintln!? A: It goes to stderr, so the error is still seen when stdout is sent to a file or another program.
Q: What's an exit code? A: The number a program gives back at the end: 0 = OK, not 0 = problem. See it with echo $?.
Q: What's args[0]? A: The program's own path. The user's arguments start at args[1].
Q: Why &args[1] and not args[1]? A: args owns the Strings. Taking args[1] would move it out of the Vec (E0507), so borrow it.
Q: What does | do in the terminal? A: It connects the stdout of one program to the stdin of the next.

- **Q:** Why can't I move a String out of a Vec with `args[1]`? **A:** It would leave a hole, and the Vec would free it again when dropped (double free). Borrow with `&args[1]`.
- **Q:** `process::exit(1)` vs `panic!`? **A:** exit = a planned stop with my own message and code. panic = a bug, exit code 101.

# Week 6 Day 3

Q: Why are wordstat's functions easy to test? A: They take &str and don't read files or print, so a test just passes a string.
Q: In a failing assert_eq!, what are left and right? A: left = what the code gave, right = what I expected.
Q: How do I run only some tests? A: cargo test word runs only tests with "word" in the name.
Q: Why can assert_eq! on decimals be risky? A: Decimals can be a tiny bit off (0.1 + 0.2 ≠ 0.3). Use an approx check, unless the result is exact.
Q: A test fails. What do I ask first? A: "Is my function wrong, or is my expectation wrong?"
Q : My test doesn't run, and there's a "never used" warning. Why? → It's missing #[test]. Every test function needs its own.

## Week 6 Day 4

Q: Why write a teach-back? A: The places where I get stuck explaining are exactly the parts I don't fully understand yet.

- **Q:** What 2 things are inside a slice like `&s[2..4]`? **A:** An address (where to start) and a length (how many). The text itself stays in the String.
- **Q:** Where does `"hello"` live? **A:** Inside the binary (program data). Nobody owns it, it lives as long as the program, and we get a `&str` to it.

## Week 6 Day 5

Q: At a marked line inside a function, how many frames are on the stack? A: One for each function that's still running: main + the called function.
Q: Where does a &[i32] from &nums point? A: Directly to the numbers on the heap (address + length), not to nums on the stack.
Q: Why does vec![1, 2] have capacity 4 after one push? A: It was full (cap 2), so push moved the data to a bigger place (cap 4).

## Week 7 Day 1

Q: What is a struct? A: My own type that groups related data with names (fields). It owns its fields.
Q: &self vs &mut self vs self? A: Read / change / take ownership, the same as &T, &mut T and T parameters.
Q: Book::new(...) vs book.is_long()? A: :: calls a function without self (associated function). . calls a method on a value.
Q: What does #[derive(Debug)] do? A: It lets me print the struct with {:?} or {:#?}.
Q: let t = book.title; then println!("{:?}", book)? A: E0382: book is partially moved. Borrow instead: &book.title.
Q: Why for book in &self.books and not self.books inside a &self method? A: Without &, the loop would take ownership of the books, but the method only borrowed them (E0507).

## Week 7 Day2

Q: Struct vs enum? A: A struct = AND (all fields together). An enum = OR (exactly one of the choices).
Q: What is Option<T>? A: An enum: Some(value) or None. Rust's replacement for null. You must handle both.
Q: What if a match forgets a choice? A: E0004 (non-exhaustive). Use \_ for "everything else".
Q: match opt { Some(s) => ... } with an Option<String>, then use opt? A: E0382: s moved the String out. Use match &opt to borrow.
Q: What does args.get(1) return? A: Option<&String>: Some(arg) if it exists, None if not. No panic.
Q: Option vs Result? A: Both are enums. Option = value or nothing (Some/None). Result = value or error (Ok/Err).

## Week 7 Day 3

Q: What is if let Some(n) = x { ... }? A: A match with only one arm: if x is Some, take the value as n and run the block. Otherwise, skip it.
Q: Is if let exhaustive? A: No. It only handles one shape, so no E0004. Add else for "everything else".
Q: What is let Some(n) = x else { ... };? A: Take the value out, or run the else block, which must leave (return, continue, break, exit). After the line, n is a normal value.
Q: let ... else with an else that doesn't leave? A: E0308: else clause of let...else does not diverge.
Q: if let vs let ... else: where does the variable live? A: if let: only inside its { }. let ... else: in the rest of the function.
Q: What does x.unwrap_or(d) do? A: The value inside Some, or d if None. Like x ?? d in TypeScript.
Q: Why #[derive(PartialEq)] on an enum? A: So == works, which assert_eq! needs. Without it: E0369.
Q: What does split_whitespace().next() return? A: Option<&str>: Some(next word) or None when no words are lef

## Week 7 · Day 4: quiz cards

- **Q:** Struct vs enum? **A:** Both create a new type. A struct = this AND this (a `Pet` has a name AND an age). An enum = this OR this (a `Light` is Red OR Green, only one at a time).
- **Q:** What is an associated function? **A:** A function in `impl` WITHOUT `self`. It CAN have parameters. Called with `Type::`: `Pet::new("Luna", 3)`, `PasswordOptions::new(length)`.
- **Q:** Why doesn't `parse_light("red").action()` compile? **A:** `parse_light` gives an `Option<Light>` (a box), not a `Light`. A box has no `.action()` (E0599). Open it first with `match` / `if let` / `let ... else`.
- **Q:** What is E0004, and why is it good? **A:** Non-exhaustive patterns: a `match` forgot a choice. When I add a new variant (like `Mul`), the compiler shows me EVERY `match` I need to update.
- **Q:** `#[derive(Debug)]` vs `{}`? **A:** `Debug` lets me print with `{:?}` (and `{:#?}`, `dbg!`). Plain `{}` needs `Display`, which is a different thing.
- **Q:** `if let Some(light) = parse_light("blue") { println!(...) }`: what prints? **A:** Nothing! `"blue"` gives `None`, so `if let` skips the block.
- **Q:** `match opt { Some(s) => ..., None => ... }` with an `Option<String>`, then `println!("{:?}", opt)`? **A:** E0382: it's a MOVE, not a `mut` problem. `Some(s)` takes the String out of `opt`. Fix: `match &opt`, so `s` only borrows.

Q: What is a validating constructor? A: A new that checks the input and returns Option<Self> (or later Result): None for impossible values. So every value that exists is a correct one.
Q: Does let ... else only work with Option? A: No, with any enum: let Ok(n) = text.parse::<f64>() else { ... }; works too.
Q: How do you match two values at once? A: Put them in a tuple: match (self, action) { (Door::Closed, Action::Open) => ..., _ => ... }.
Q: match args[i] { "--x" => ... } gives E0308. Why? A: args[i] is a String, "--x" is a &str. Use match args[i].as_str().
Q: other => vs _ =>? A: Both catch everything else. other also gives the value a name you can use.
Q: assert!(x), .is_none(), .is_some(), .unwrap()? A: assert! checks a bool is true. is_none/is_some ask an Option if it's empty or full. unwrap takes the value out of Some, and crashes on None (OK in tests).
Q: fn birthday(&self) { self.age += 1; }? A: E0594: &self can only read. Use &mut self

## Week 8 day 1

Q: Package vs crate? A: Package = the project with a Cargo.toml. Crate = one thing Rust compiles: a binary (main.rs, a program) or a library (lib.rs, code for other code).
Q: What does pub do? A: Makes an item visible outside its module (like export). Everything is private by default.
Q: pub struct → are the fields public? A: No! Each field needs its own pub (E0451 / E0616). A pub enum makes all variants public.
Q: How do you put a module in its own file? A: Write the code in src/name.rs, and add mod name; in the parent (main.rs / lib.rs). Without that line, Rust ignores the file.
Q: How does main.rs use lib.rs in the same package? A: By the package name: use wordstat::count*words;.
Q: use super::* in tests? A: tests is a module. super = its parent (the file around it). _ = everything.
Q: What does map.get(key) return? A: Option<&V>: Some(&value) or None.
Q: How do you count with a HashMap? A: let c = map.entry(key).or_insert(0); \_c += 1;. _ follows the reference to change the number inside the map.
Q: Does a HashMap keep an order? A: No. The order can change between runs.

## Week 8 day 2

Q: Why a Status enum instead of done: bool? A: An enum is exactly ONE state. Booleans can contradict each other (done and in*progress both true). Wrong states become impossible.
Q: What does "low" | "l" => mean in a match? A: One arm for several patterns: "low" OR "l".
Q: What does text.split_once(' ') return? A: Option<(&str, &str)>: the parts before and after the FIRST space, or None if there's no space.
Q: Why make TaskList's fields private? A: So all changes go through its methods (add, done, remove), and the list always stays correct (no wrong ids).
Q: What is a "getter" like fn tasks(&self) -> &[Task]? A: A method that lets others LOOK at private data (a read-only borrow) without changing it.
Q: In main.rs, use crate::model::TaskList; fails. Why? A: In main.rs, crate = the binary. The library is reached by its name: use tasks::model::TaskList; (E0432).
Q: Why avoid a lazy * in match command? A: Without \_, adding a new variant makes the compiler show you every place to update (E0004).

## Week 8 day 3

Q: How big is a String on the stack? A: Always 24 bytes: pointer, length, capacity. The letters are on the heap.
Q: What does a move copy? A: Only the small part on the stack (24 bytes for a String). The heap data stays where it is.
Q: Why is Option<Box<T>> the same size as Box<T>? A: A Box is never at address 0, so Rust uses 0 for None. This is called a niche.
Q: How big is an enum? A: As big as its biggest variant, plus a mark for which variant it is (sometimes the mark is free).
Q: What is padding? A: Empty bytes in a struct, so that every field starts at a good address.
Q: What does E0507 cannot move out of … behind a shared reference mean? A: I only borrowed it, so I can't take it. Use .clone(), or borrow it with &.
Q: What does fs::write do if the file already exists? A: It replaces everything in it.
Q: What is a round-trip test? A: Save, then load, and check that you get the same data back.
Q: "No file" vs "damaged file"? A: No file → start empty. Damaged → stop, so the next save doesn't destroy the data.

## Week 8 day 4

Q: Three booleans or one enum for a state? A: An enum. Booleans can contradict each other. An enum is exactly one state.
Q: Where do you put data that exists only in one state (like a due day)? A: Inside that enum variant: Borrowed { member_id, due_day }.
Q: What does for x in list do to a Vec? A: It eats it (moves every item). Use for x in &list if you need the list later.
Q: Why can't you push to a Vec while a loop reads it? A: push can move the list to a new place, and the loop would read freed memory (E0502).
Q: What does r.method() need to be OK when r is a &T? A: The method must take &self. If it takes self, it wants to own the value (E0507).

## Week 9 day 1

Q: panic! or Result? A: A bug (the programmer's mistake) → panic. A problem that normally happens (missing file, wrong input) → Result.
Q: What does Result have that Option doesn't? A: The reason: Err(why). None only says "no".
Q: What does ? do? A: Opens Ok/Some and goes on. On Err/None it leaves the function and returns it to the caller.
Q: When can't you use ?? A: When the function doesn't return a Result or Option (E0277).
Q: What does .ok() do? A: Turns a Result into an Option: Ok(x) → Some(x), Err(\_) → None.
Q: unwrap or expect? A: expect, because your text says why it should never fail.
Q: What does Ok(()) mean? A: It worked, and there is nothing to give back.

## Week 9 day 2

Q: Why an error enum and not a String? A: The program can match on it and react differently. A text is only for people.
Q: What does impl fmt::Display for MyError do? A: Tells Rust how to show it with {}. You also get .to_string().
Q: What does write!(f, ...) do? A: Like println!, but it writes into f.
Q: What does ? do before it leaves with an error? A: It converts the error to the type in the signature, with From.
Q: One function, two different error types. What now? A: An own enum with a variant for each, and one impl From for each.
Q: What is E0515? A: Returning a reference to a local variable. It's freed at the end of the function. Return an owned value or an Option<&T>.
Q: What does Display do for my error? A: It makes the text for {}.
Q: What does From do for my error? A: It packs another error type into mine. ? calls it.
Q: Why does from have no &self? A: It makes a new value, like new().
Q: unexpected closing delimiter? A: A } too many. Look where it says "might not be properly closed".

## Week 9 day 3

Q: What does #[error("...")] do? A: It writes the Display text for this variant.
Q: What does #[from] do? A: It writes the impl From block, so that ? can pack the error.
Q: thiserror or anyhow? A: thiserror when other code gets the error, anyhow when a person reads it.
Q: What does .context("...") do? A: It puts a sentence on top. The old error becomes "Caused by".
Q: .ok() and .ok_or(e)? A: .ok(): Result → Option. .ok_or(e): Option → Result, with my reason.
Q: When does a derive run? A: While the program compiles. It writes normal Rust code.
