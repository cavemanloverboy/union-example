use std::hint::black_box;

#[repr(C)]
pub struct PayloadWithMeta1C {
    // 8 cachelines
    pub payload: [u64; 64],

    pub meta1: Meta1C,
}

impl PayloadWithMeta1C {
    #[inline(always)]
    fn to_2(self, meta2: Meta2C) -> PayloadWithMeta2C {
        PayloadWithMeta2C {
            payload: self.payload,
            meta2,
        }
    }
}

#[repr(C)]
pub struct PayloadWithMeta2C {
    // 8 cachelines
    pub payload: [u64; 64],

    pub meta2: Meta2C,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct Meta1C {
    pub meta: [u64; 8],
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct Meta2C {
    pub metax: [u8; 32],
    pub metay: [u8; 32],
}

/// Path A: to_2 — build a NEW struct (self is consumed)
///
///   BEFORE (PayloadWithMeta1C)          AFTER (PayloadWithMeta2C, new memory)
///   ┌──────────┬─────────┐             ┌──────────┬─────────┐
///   │ payload  │ meta1   │             │ payload  │ meta2   │
///   │ 512 B    │ 64 B    │             │ 512 B    │ 64 B    │
///   └──────────┴─────────┘             └──────────┴─────────┘
///
///   payload [0..512)   ── copy 512 B ──►  payload [0..512)
///   meta1   [512..576)   (discarded)     meta2   [512..576) ◄── meta2 param
///
///   Between START / END: payload memcpy + meta2 write
///
/// going from meta1->meta2 produces:
///
/// lea     rbx, [rsp, +, 1856]
/// mov     r15, qword, ptr, [rip, +, memcpy@GOTPCREL]
/// mov     edx, 512
/// mov     rdi, rbx
/// call    r15
/// movaps  xmm0, xmmword, ptr, [rsp]
/// movaps  xmm1, xmmword, ptr, [rsp, +, 16]
/// movaps  xmm2, xmmword, ptr, [rsp, +, 32]
/// movaps  xmm3, xmmword, ptr, [rsp, +, 48]
/// movups  xmmword, ptr, [rsp, +, 2368], xmm0
/// movups  xmmword, ptr, [rsp, +, 2384], xmm1
/// movups  xmmword, ptr, [rsp, +, 2400], xmm2
/// movups  xmmword, ptr, [rsp, +, 2416], xmm3
pub fn demo() {
    let payload_with_meta1 = black_box(PayloadWithMeta1C {
        payload: [1; 64],
        meta1: Meta1C { meta: [1; 8] },
    });
    let meta2 = black_box(Meta2C::default());

    asm_comment!("START");
    let payload_with_meta2 = payload_with_meta1.to_2(meta2);
    asm_comment!("END");
    black_box(payload_with_meta2);
}
