macro_rules! asm_comment {
    ($comment:literal) => {
        std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
        unsafe {
            std::arch::asm!(
                concat!("/* ", $comment, " */"),
                options(nostack, preserves_flags)
            );
        }
        std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
    };
}

mod second_struct;
mod with_enum;
mod with_union;

fn main() {
    // Path A: to_2 — build a NEW struct (self is consumed)
    //
    //   BEFORE (PayloadWithMeta1C)          AFTER (PayloadWithMeta2C, new memory)
    //   ┌──────────┬─────────┐             ┌──────────┬─────────┐
    //   │ payload  │ meta1   │             │ payload  │ meta2   │
    //   │ 512 B    │ 64 B    │             │ 512 B    │ 64 B    │
    //   └──────────┴─────────┘             └──────────┴─────────┘
    //
    //   payload [0..512)   ── copy 512 B ──►  payload [0..512)
    //   meta1   [512..576)   (discarded)     meta2   [512..576) ◄── meta2 param
    //
    //   Between START / END: payload memcpy + meta2 write
    //
    // going from meta1->meta2 produces:
    //
    // lea     rbx, [rsp, +, 1856]
    // mov     r15, qword, ptr, [rip, +, memcpy@GOTPCREL]
    // mov     edx, 512
    // mov     rdi, rbx
    // call    r15
    // movaps  xmm0, xmmword, ptr, [rsp]
    // movaps  xmm1, xmmword, ptr, [rsp, +, 16]
    // movaps  xmm2, xmmword, ptr, [rsp, +, 32]
    // movaps  xmm3, xmmword, ptr, [rsp, +, 48]
    // movups  xmmword, ptr, [rsp, +, 2368], xmm0
    // movups  xmmword, ptr, [rsp, +, 2384], xmm1
    // movups  xmmword, ptr, [rsp, +, 2400], xmm2
    // movups  xmmword, ptr, [rsp, +, 2416], xmm3
    second_struct::demo();

    // Path B: enum — tagged meta IN PLACE, but tag + meta must be written
    //
    //   BEFORE                              AFTER (same struct)
    //   ┌──────────┬──┬─────────┐           ┌──────────┬──┬─────────┐
    //   │ payload  │tg│ meta1   │           │ payload  │tg│ meta2   │
    //   │ 512 B    │  │ 64 B    │           │ 512 B    │  │ 64 B    │
    //   └──────────┴──┴─────────┘           └──────────┴──┴─────────┘
    //                              tag (tg) stores active variant
    //
    //   payload [0..512)   ──────────────►  payload [0..512)     no copy
    //   tag     (discrim.) ── write 1 ───►  tag = Meta2          enum tag update
    //   meta1   [512..576) ── overwrite ─►  meta2   [512..576)   meta2 param
    //
    //   `enum Meta` is 72 B (tag + padding + 64 B data) vs union's 64 B.
    //   Assignment rebuilds the whole enum (tag + data), not just 64 B.
    //
    // going from meta1->meta2 produces:
    //
    // movaps  xmm0, xmmword, ptr, [rsp, +, 656]
    // movaps  xmm1, xmmword, ptr, [rsp, +, 672]
    // movaps  xmm2, xmmword, ptr, [rsp, +, 688]
    // movaps  xmm3, xmmword, ptr, [rsp, +, 704]
    // movups  xmmword, ptr, [rsp, +, 1236], xmm0
    // movups  xmmword, ptr, [rsp, +, 1252], xmm1
    // movups  xmmword, ptr, [rsp, +, 1268], xmm2
    // movups  xmmword, ptr, [rsp, +, 1284], xmm3
    // mov     dword, ptr, [rsp, +, 520], 1          ← write enum tag (Meta2)
    // movups  xmm0, xmmword, ptr, [rsp, +, 1232]
    // movups  xmmword, ptr, [rsp, +, 524], xmm0     ← scatter full enum into slot
    // movups  xmmword, ptr, [rsp, +, 540], xmm0
    // movups  xmmword, ptr, [rsp, +, 556], xmm0
    // movups  xmmword, ptr, [rsp, +, 572], xmm0
    // mov     eax, dword, ptr, [rsp, +, 1296]
    // mov     dword, ptr, [rsp, +, 588], eax
    with_enum::demo();

    // Path C: union — overwrite meta IN PLACE
    //
    //   BEFORE                              AFTER (same struct)
    //   ┌──────────┬─────────┐             ┌──────────┬─────────┐
    //   │ payload  │ meta1   │             │ payload  │ meta2   │
    //   │ 512 B    │ 64 B    │             │ 512 B    │ 64 B    │
    //   └──────────┴─────────┘             └──────────┴─────────┘
    //
    //   payload [0..512)   ──────────────►  payload [0..512)     no copy
    //   meta1   [512..576) ── overwrite ─►  meta2   [512..576)   meta2 param
    //
    //   union Meta @ offset 512 — two field names, one 64 B storage:
    //   ┌──────────────────┐
    //   │ meta1 ──┐        │   meta.meta2 = meta2 writes here;
    //   │ meta2 ──┘  64 B  │   overwrites whatever meta1 held
    //   └──────────────────┘
    //
    //   Between START UNION / END UNION: meta2 write only (no payload copy)
    //
    // going from meta1->meta2 produces:
    //
    // movaps  xmm0, xmmword, ptr, [rsp, +, 64]
    // movaps  xmm1, xmmword, ptr, [rsp, +, 80]
    // movaps  xmm2, xmmword, ptr, [rsp, +, 96]
    // movaps  xmm3, xmmword, ptr, [rsp, +, 112]
    // movups  xmmword, ptr, [rsp, +, 688], xmm3
    // movups  xmmword, ptr, [rsp, +, 672], xmm2
    // movups  xmmword, ptr, [rsp, +, 656], xmm1
    // movups  xmmword, ptr, [rsp, +, 640], xmm0
    with_union::demo();
}
