use std::hint::black_box;

use crate::second_struct::{Meta1C, Meta2C};

#[repr(C)]
pub struct PayloadWithMetaUnion {
    // 8 cachelines
    pub payload: [u64; 64],
    pub meta: Meta,
}
pub union Meta {
    pub meta1: Meta1C,
    pub meta2: Meta2C,
}

/// Path C: union — overwrite meta IN PLACE
///
///   BEFORE                              AFTER (same struct)
///   ┌──────────┬─────────┐             ┌──────────┬─────────┐
///   │ payload  │ meta1   │             │ payload  │ meta2   │
///   │ 512 B    │ 64 B    │             │ 512 B    │ 64 B    │
///   └──────────┴─────────┘             └──────────┴─────────┘
///
///   payload [0..512)   ──────────────►  payload [0..512)     no copy
///   meta1   [512..576) ── overwrite ─►  meta2   [512..576)   meta2 param
///
///   union Meta @ offset 512 — two field names, one 64 B storage:
///   ┌──────────────────┐
///   │ meta1 ──┐        │   meta.meta2 = meta2 writes here;
///   │ meta2 ──┘  64 B  │   overwrites whatever meta1 held
///   └──────────────────┘
///
///   Between START UNION / END UNION: meta2 write only (no payload copy)
///
/// going from meta1->meta2 produces:
///
/// movaps  xmm0, xmmword, ptr, [rsp, +, 64]
/// movaps  xmm1, xmmword, ptr, [rsp, +, 80]
/// movaps  xmm2, xmmword, ptr, [rsp, +, 96]
/// movaps  xmm3, xmmword, ptr, [rsp, +, 112]
/// movups  xmmword, ptr, [rsp, +, 688], xmm3
/// movups  xmmword, ptr, [rsp, +, 672], xmm2
/// movups  xmmword, ptr, [rsp, +, 656], xmm1
/// movups  xmmword, ptr, [rsp, +, 640], xmm0
#[inline(always)]
pub fn demo() {
    let mut payload_with_meta_union = black_box(PayloadWithMetaUnion {
        payload: [1; 64],
        meta: Meta {
            meta1: Meta1C { meta: [1; 8] },
        },
    });
    let meta2 = black_box(Meta2C::default());

    asm_comment!("START UNION");
    payload_with_meta_union.meta.meta2 = meta2;
    asm_comment!("END UNION");
    black_box(payload_with_meta_union);
}
