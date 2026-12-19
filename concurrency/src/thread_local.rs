// ThreadLocal
// thread-local storage (TLS)
// 可以存储数据到全局变量中
// 每个线程都存储这个变量的副本
// 线程不会分享这个数据，副本是线程独有的。所以对它访问不需要同步控制

use std::cell::RefCell;
use std::thread;

#[test]
fn thread_local() {
    thread_local!(static COUNTER: RefCell<u32> = RefCell::new(1));
    COUNTER.with(|count| {
        *count.borrow_mut() = 2;
    });

    // 子线程内部修改数据只是，影响子线程数据
    let hande1 = thread::spawn(move || {
        // 该线程副本 当前值 还是 1
        COUNTER.with(|count| {
            *count.borrow_mut() += 1; // 2
        });
        COUNTER.with(|count| {
            println!("from a thread 1: c = {}", *count.borrow());
        })
    });
    let hande2 = thread::spawn(move || {
        // 该线程副本 当前值 还是 1
        COUNTER.with(|count| {
            *count.borrow_mut() += 1; // 2
        });
        COUNTER.with(|count| {
            println!("from a thread 2: c = {}", *count.borrow());
        })
    });
    hande1.join().unwrap();
    hande2.join().unwrap();

    COUNTER.with(|count| {
        println!("from a main: c = {}", *count.borrow()); // 2
    })
}