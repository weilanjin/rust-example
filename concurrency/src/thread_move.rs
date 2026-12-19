use std::thread;

// move 闭包
// 在闭包内，是否获取变量的所有权，如果需要获取就要加上 move
#[test]
fn thread_move() {
    let x = 100;

    // move 把 x 交给了一个子线程
    // x 是 i32 实现了 Copy trait
    // 实际 move 复制了 x

    let handle = thread::spawn(move || {
       println!("hello from a thread x: {}", x); // 100
    });
    handle.join().unwrap();

    let handle = thread::spawn(move || {
        println!("hello from a thread again x: {}", x); // 100
    });
    handle.join().unwrap();

    let handle = thread::spawn(|| {
        println!("hello from a thread without move");
    });
    handle.join().unwrap();
}