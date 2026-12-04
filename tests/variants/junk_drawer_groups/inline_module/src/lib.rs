pub mod first { pub fn sum() -> u32 { crate::util::op1() + crate::util::op2() + crate::util::op3() + crate::util::op4() } }
pub mod second { pub fn sum() -> u32 { crate::util::op5() + crate::util::op6() + crate::util::op7() + crate::util::op8() } }

// padding
pub mod util {
    pub fn op1() -> u32 { 1 }
    pub fn op2() -> u32 { 2 }
    pub fn op3() -> u32 { 3 }
    pub fn op4() -> u32 { 4 }
    pub fn op5() -> u32 { 5 }
    pub fn op6() -> u32 { 6 }
    pub fn op7() -> u32 { 7 }
    pub fn op8() -> u32 { 8 }
}
