use std::hint::black_box;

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

#[repr(C)]
pub struct PayloadWithMeta1C {
    // 8 cachelines
    pub payload: [u64; 64],

    pub meta1: Meta1C,
}

impl PayloadWithMeta1C {
    #[inline]
    fn to_2(self, meta2: Meta2C) -> PayloadWithMeta2C {
        PayloadWithMeta2C {
            payload: self.payload,
            meta2,
        }
    }
}
#[repr(C)]
pub struct PayloadWithMeta2C {
    // One cacheline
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

pub union Meta {
    pub meta1: Meta1C,
    pub meta2: Meta2C,
}

#[repr(C)]
pub struct PayloadWithMetaUnion {
    // 8 cachelines
    pub payload: [u64; 64],
    pub meta: Meta,
}

fn main() {
    let payload_with_meta = black_box(PayloadWithMeta1C {
        payload: [1; 64],
        meta1: Meta1C::default(),
    });
    let meta2 = black_box(Meta2C::default());

    asm_comment!("START");
    let new_payload_with_meta = payload_with_meta.to_2(meta2);
    asm_comment!("END");
    black_box(new_payload_with_meta);

    // NOW WITH META UNION
    let mut payload_with_meta_union = black_box(PayloadWithMetaUnion {
        payload: [1; 64],
        meta: Meta {
            meta1: Meta1C::default(),
        },
    });
    let meta2 = black_box(Meta2C::default());

    asm_comment!("START UNION");
    payload_with_meta_union.meta.meta2 = meta2;
    asm_comment!("END UNION");
    black_box(payload_with_meta_union);
}
