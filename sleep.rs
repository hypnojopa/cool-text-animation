pub fn wait() {
    let timer: u64 = 5;
    std::thread::sleep(std::time::Duration::from_millis(timer));
}
