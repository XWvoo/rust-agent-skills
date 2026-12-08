---
name: rust-ownership-borrowing
description: Fix Rust borrow checker and lifetime errors properly instead of sprinkling clone(), Rc, or 'static. Use when you hit E0499, E0502, E0505, E0382, E0597, E0716 or "does not live long enough", or when choosing between owned and borrowed types in signatures.
---

# Ownership and borrowing

The borrow checker is usually pointing at a real design question: **who owns this data, and for how long?** Answer that, and the error disappears. Adding `.clone()` until it compiles hides the question and often the bug.

## Before you change anything

1. Read the full compiler error, including the `note:` and `help:` lines. Run `rustc --explain EXXXX` if unsure.
2. Find the two conflicting uses the error points at.
3. Decide which fix below matches the actual ownership story.

## Choosing types in function signatures

| Parameter needs to… | Take |
|---|---|
| Read a string | `&str` (not `&String`) |
| Read a list | `&[T]` (not `&Vec<T>`) |
| Read a path | `&Path` or `impl AsRef<Path>` |
| Keep / store the value | `T` (owned) — let the caller decide whether to clone |
| Maybe modify, usually not | `Cow<'_, str>` |
| Mutate in place | `&mut T` |

Return owned values (`String`, `Vec<T>`) unless you are returning a view into an input, in which case tie the lifetime to that input.

## Common errors and the right fix

**E0502 / E0499 — borrowed as mutable while also borrowed**
```rust
// error: `v` borrowed immutably by `first`, then mutably by push
let first = &v[0];
v.push(4);
println!("{first}");
```
Fix by shortening the borrow: copy out what you need (`let first = v[0];` for `Copy` types), or reorder so the shared borrow ends before the mutation.

**Mutating one field while iterating another (same struct)**
Borrow the fields separately instead of going through `&mut self` methods:
```rust
let Self { items, total, .. } = self;
for item in items.iter() {
    *total += item.price;
}
```

**E0382 — use after move**
Ask: should the callee *own* it? If not, change the callee to borrow. If yes and you still need it after, clone **once, deliberately**, at the call site.

**E0597 / E0716 — does not live long enough / temporary dropped**
A reference outlives the thing it points to. Bind the temporary to a `let` so it lives for the block, or return an owned value instead of a reference.

**Returning a reference to a local**
You cannot. Return the owned value (`String`, not `&str`).

**Struct holding references (`struct Parser<'a>`)**
Fine for short-lived views (parsers, iterators). For long-lived application state, store owned data. If lifetime parameters start spreading to every type, switch to owned data.

## When shared ownership is actually right

- `Rc<T>` / `Arc<T>`: several owners with no single clear owner (graphs, caches, shared config). Use `Arc` only when crossing threads.
- `RefCell<T>` / `Mutex<T>` / `RwLock<T>`: interior mutability. Reach for these last; they move borrow errors to runtime panics or deadlocks.
- Many cross-references between nodes: prefer indices into a `Vec` (an arena) over `Rc<RefCell<>>` webs.

## Anti-patterns to avoid

- `.clone()` added only to silence an error, especially inside loops.
- `&'static` or `Box::leak` to escape a lifetime error.
- `Rc<RefCell<T>>` as the default for every struct.
- `&String`, `&Vec<T>`, `&Box<T>` in parameters.
- Wrapping everything in `Arc<Mutex<>>` "for later".

## Checklist

- [ ] Each clone that remains is intentional and outside hot loops.
- [ ] Parameters borrow the most general type (`&str`, `&[T]`).
- [ ] No `'static` or leaks introduced to satisfy the compiler.
- [ ] Shared ownership is used only where there is genuinely no single owner.
