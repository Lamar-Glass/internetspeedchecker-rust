use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

pub struct Spinner {
    running: Arc<AtomicBool>,
}

impl Spinner {
    pub fn start(msg: &str) -> Self {
        let running = Arc::new(AtomicBool::new(true));
        let r = running.clone();
        let m = msg.to_string();
        thread::spawn(move || {
            let frames = ['/', '-', '\\', '|'];
            let mut i = 0;
            while r.load(Ordering::Relaxed) {
                eprint!("\r{} {} ", m, frames[i % frames.len()]);
                i += 1;
                thread::sleep(Duration::from_millis(150));
            }
            eprint!("\r{}   \r", " ".repeat(m.len() + 2));
        });
        Spinner { running }
    }

    pub fn done_msg(&self, msg: &str) {
        self.running.store(false, Ordering::Relaxed);
        thread::sleep(Duration::from_millis(50));
        eprintln!("\r{}", msg);
    }

    pub fn stop(&self) {
        self.running.store(false, Ordering::Relaxed);
    }
}

impl Drop for Spinner {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
    }
}
