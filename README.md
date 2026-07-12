# `union`

Pedagogical scratch repo: swap a 64-byte `meta1` → `meta2` on a struct with a 512-byte payload, three ways.

## Summary

All paths share the same layout: `[512 B payload][64 B meta]`. The goal is to see what codegen you get when you "change meta type" without touching payload.


| path | module          | what it does                                                     |
| ---- | --------------- | ---------------------------------------------------------------- |
| A    | `second_struct` | `PayloadWithMeta1C::to_2` — new struct, copies payload + meta    |
| B    | `with_enum`     | `meta = Meta::Meta2(...)` — tagged enum, tag + full enum rebuild |
| C    | `with_union`    | `meta.meta2 = meta2` — overwrites meta in place                  |


With `black_box` on inputs, path A emits a 512-byte `memcpy` + 64-byte meta copy between `START` / `END`. Path B writes the discriminant and scatters ~72 bytes of enum storage. Path C is 8 vector ops (meta only).

Without `black_box`, LLVM often elides the payload copy on path A anyway — so you may conclude unions are free until you pin the values.

## Usage

```bash
cargo build
cargo asm union::main
```

Look for asm comments:

- `START` / `END` — struct transform
- `START ENUM` / `END ENUM` — enum assign
- `START UNION` / `END UNION` — C union write

Diagrams and sample asm live in the module docs / `main.rs` comments.

## Notes

- `Meta1C` and `Meta2C` are both 64 bytes (`#[repr(C)]`); required for the C union overlay.
- Union **writes** are safe; union **reads** need `unsafe` (not exercised here).

Also note that we can go further with avx512 if available. With `RUSTFLAGS="-C target-cpu=native" cargo asm union::main` we see a single 64B load/store between the barriers :D

```
 #MEMBARRIER
 #APP
 #       START, UNION
 #NO_APP
 #MEMBARRIER
 vmovups zmm0, zmmword, ptr, [rsp, +, 656]
 vmovups zmmword, ptr, [rsp, +, 512], zmm0
 #MEMBARRIER
 #APP
 #       END, UNION
 #NO_APP
 #MEMBARRIER  
```

