use std::hint::black_box;

use crate::second_struct::{Meta1C, Meta2C};

/// Tagged meta: Rust tracks which variant is active (unlike `union Meta`).
#[repr(C)]
#[derive(Clone, Copy)]
#[allow(unused)]
pub enum Meta {
    Meta1(Meta1C),
    Meta2(Meta2C),
}

#[repr(C)]
pub struct PayloadWithMetaEnum {
    pub payload: [u64; 64],
    pub meta: Meta,
}

/// Path B: enum — tagged meta IN PLACE, but tag + payload must be written
///
///   BEFORE                              AFTER (same struct)
///   ┌──────────┬──┬─────────┐           ┌──────────┬──┬─────────┐
///   │ payload  │tg│ meta1   │           │ payload  │tg│ meta2   │
///   │ 512 B    │  │ 64 B    │           │ 512 B    │  │ 64 B    │
///   └──────────┴──┴─────────┘           └──────────┴──┴─────────┘
///                              tag (tg) stores active variant
///
///   payload [0..512)   ──────────────►  payload [0..512)     no copy
///   tag     (discrim.) ── write 1 ───►  tag = Meta2          enum tag update
///   meta1   [512..576) ── overwrite ─►  meta2   [512..576)   meta2 param
///
///   `enum Meta` is 72 B (tag + padding + 64 B data) vs union's 64 B.
///   Assignment rebuilds the whole enum (tag + data), not just 64 B.
///
/// going from meta1->meta2 produces:
///
/// movaps  xmm0, xmmword, ptr, [rsp, +, 656]
/// movaps  xmm1, xmmword, ptr, [rsp, +, 672]
/// movaps  xmm2, xmmword, ptr, [rsp, +, 688]
/// movaps  xmm3, xmmword, ptr, [rsp, +, 704]
/// movups  xmmword, ptr, [rsp, +, 1236], xmm0
/// movups  xmmword, ptr, [rsp, +, 1252], xmm1
/// movups  xmmword, ptr, [rsp, +, 1268], xmm2
/// movups  xmmword, ptr, [rsp, +, 1284], xmm3
/// mov     dword, ptr, [rsp, +, 520], 1          ← write enum tag (Meta2)
/// movups  xmm0, xmmword, ptr, [rsp, +, 1232]
/// movups  xmmword, ptr, [rsp, +, 524], xmm0     ← scatter full enum into slot
/// movups  xmmword, ptr, [rsp, +, 540], xmm0
/// movups  xmmword, ptr, [rsp, +, 556], xmm0
/// movups  xmmword, ptr, [rsp, +, 572], xmm0
/// mov     eax, dword, ptr, [rsp, +, 1296]
/// mov     dword, ptr, [rsp, +, 588], eax
#[inline(always)]
pub fn demo() {
    let mut payload_with_meta_enum = black_box(PayloadWithMetaEnum {
        payload: [1; 64],
        meta: Meta::Meta1(Meta1C { meta: [1; 8] }),
    });
    let meta2 = black_box(Meta2C::default());

    asm_comment!("START ENUM");
    payload_with_meta_enum.meta = Meta::Meta2(meta2);
    asm_comment!("END ENUM");
    black_box(payload_with_meta_enum);
}
