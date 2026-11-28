use std::time::{Duration, Instant};

pub struct Timer {
    label: String,
    start: Instant,
    stopped: bool,
}

impl Timer {
    pub fn start(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            start: Instant::now(),
            stopped: false,
        }
    }

    #[allow(dead_code)]
    pub fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }

    #[allow(dead_code)]
    pub fn stop(&mut self) -> Duration {
        self.stopped = true;
        let elapsed = self.start.elapsed();
        println!("[timer] {}: {:.2?}", self.label, elapsed);
        elapsed
    }

    #[allow(dead_code)]
    pub fn time<T>(label: impl Into<String>, f: impl FnOnce() -> T) -> (T, Duration) {
        let label = label.into();
        let start = Instant::now();
        let result = f();
        let elapsed = start.elapsed();
        println!("[timer] {label}: {:.2?}", elapsed);
        (result, elapsed)
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        if !self.stopped {
            println!("[timer] {}: {:.2?}", self.label, self.start.elapsed());
        }
    }
}
