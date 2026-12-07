#[test]
fn panic() {
    /*
    cehi
    stack backtrace:
       0: __rustc::rust_begin_unwind
                 at /rustc/8bab26f4f68e0e26f0bb7960be334d5b520ea452/library/std/src/panicking.rs:689:5
       1: core::panicking::panic_fmt
                 at /rustc/8bab26f4f68e0e26f0bb7960be334d5b520ea452/library/core/src/panicking.rs:80:14
       2: base::error::panic
                 at ./src/error.rs:3:5
       3: base::error::panic::{closure#0}
                 at ./src/error.rs:2:11
       4: <base::error::panic::{closure#0} as core::ops::function::FnOnce<()>>::call_once
     */
    panic!("带有栈信息")
}