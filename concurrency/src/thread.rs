use std::thread;

#[test]
fn thread() {
    let handle = thread::spawn(|| {
        println!("hello from a thread!");
        200
    });

    // 等待子线程 结果阻塞返回
    match handle.join() {
        Ok(result) => println!("thread result {:?}", result),
        Err(e) => panic!("error: {:?}", e)
    }
}

// 启动两个协程
#[test]
fn thread_2() {
    let handle1 = thread::spawn(|| {
        println!("first from a thread!");
    });
    let handle2 = thread::spawn(|| {
        println!("second from a thread!");
    });

    // 通过 join 等待这些线程完成
    handle1.join().unwrap();
    handle2.join().unwrap();
}

// 启动 n 个协程
// 使用一个 Vector 保存线程的 handles
#[test]
fn thread_n() {
    const N:isize = 10;
    let handles:Vec<_> = (0..N).map(|i| {
        thread::spawn(move || {
            println!("thread number {}", i);
        })
    }).collect();

    for h in handles {
        h.join().unwrap();
    }
}

