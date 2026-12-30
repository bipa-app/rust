//@ edition: 2024
// When pub async fn is monomorphized, its implementation coroutine is also monomorphized
//@ compile-flags: --crate-type=lib

//~ MONO_ITEM fn async_fn @@
//~ MONO_ITEM fn async_fn::{closure#0} @@
#[unsafe(no_mangle)]
pub async fn async_fn(x: u64) -> bool {
    true
}

pub struct Struct;

impl Struct {
    //~ MONO_ITEM fn Struct::async_method @@
    //~ MONO_ITEM fn Struct::async_method::{closure#0} @@
    #[inline(never)]
    #[unsafe(no_mangle)]
    pub async fn async_method(self, x: u64) -> bool {
        true
    }
}
