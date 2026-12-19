use std::thread;

// scoped 如果没有手工调用 join, 在这个函数返回前会自动 join
#[test]
fn thread_scope() {
    let mut a = vec![1, 2, 3];
    let mut x = 0;

    // 对 a 只是读，对 x 只有单线程的写，所以不用考虑并发问题
    thread::scope(|s | {
        s.spawn(|| {
            println!("thread 1");
            dbg!(&a)
        });
        s.spawn(|| {
            println!("thread 2");
            x += a[0] + a[2];
        });
        println!("from the main thread");
    });
    a.push(4);
    println!("a {:?}, x {}", a, x);
}