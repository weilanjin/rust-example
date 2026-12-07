use std::thread;

#[test]
fn thread_info() {
    let cur_thread = thread::current();
    // thread id: ThreadId(2) name: "thread_info::thread_info"
    println!("thread id: {:?} name: {:?}", cur_thread.id(), cur_thread.name().unwrap())
}

#[test]
fn thread_set_info() {
    
}