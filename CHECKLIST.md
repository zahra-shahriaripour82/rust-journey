# My code review checklist

- [x] Names say what the thing is
- [x] Functions borrow (&str, &[T]) when they only look
- [x] No .clone() that I can't explain
- [x] match without a lazy \_ on my own enums
- [x] pub only where another module needs it
- [x] Every way it can fail has an answer
- [x] There are tests
