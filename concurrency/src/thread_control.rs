// control
// 类似 go Context.WithCancel 父 goroutine 可以传递给子 goroutine 信号

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[test]
fn thread_control() {
    let (flag, control) = make_pair();
}

// 子线程持有的标志位
struct Flag {
    alive: Arc<AtomicBool>,
}

impl Flag {
    // 子线程循环调用，判断是否继续存活
    fn alive(&self) -> bool {
        self.alive.load(Ordering::Relaxed)
    }
}

// 主线程持有的控制器
struct Control {
    alive: Arc<AtomicBool>,
    interrupted: Arc<AtomicBool>, // 记录是否被中断
}

impl Control {
    // 正常停止线程
    fn stop(&self) {
        self.alive.store(false, Ordering::Relaxed);
    }

    // 中断线程（模拟异常中断）
    fn interrupt(&self) {
        self.alive.store(false, Ordering::Relaxed);
        self.interrupted.store(true, Ordering::Relaxed);
    }
}