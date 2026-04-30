use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};
use std::sync::RwLock;
use std::time::{Duration, Instant};

#[derive(Clone,Copy, Debug, PartialEq)]

pub enum CircuitState{
    Closed,
    Open,
    HalfOpen,
}

pub struct CircuitBreaker {
    state: AtomicU8,          
    failure_count: AtomicU32,
    success_count: AtomicU32,
    failure_threshold: u32,   
    recovery_timeout: Duration,
    last_failure_time: std::sync::Mutex<Option<Instant>>,
}

impl CircuitBreaker {
    pub fn new() -> Self {
        Self {
            state: AtomicU8::new(0),
            failure_count: AtomicU32::new(0),
            success_count: AtomicU32::new(0),
            failure_threshold: 5,
            recovery_timeout: Duration::from_secs(30),
            last_failure_time: std::sync::Mutex::new(None),
        }
    }

    pub fn get_state(&self) -> CircuitState {
        match self.state.load(Ordering::SeqCst) {
            0 => CircuitState::Closed,
            1 => {
                
                let last = self.last_failure_time.lock().unwrap();
                if let Some(t) = *last {
                    if t.elapsed() > self.recovery_timeout {
                        drop(last);
                        self.state.store(2, Ordering::SeqCst); 
                        return CircuitState::HalfOpen;
                    }
                }
                CircuitState::Open
            }
            _ => CircuitState::HalfOpen,
        }
    }

    pub fn record_success(&self) {
        self.failure_count.store(0, Ordering::SeqCst);
        self.state.store(0, Ordering::SeqCst); 
    }

    pub fn record_failure(&self) {
        let count = self.failure_count.fetch_add(1, Ordering::SeqCst) + 1;
        if count >= self.failure_threshold {
            self.state.store(1, Ordering::SeqCst); 
            *self.last_failure_time.lock().unwrap() = Some(Instant::now());
        }
    }

   
    pub fn can_pass(&self) -> bool {
        match self.get_state() {
            CircuitState::Closed => true,
            CircuitState::Open => false,
            CircuitState::HalfOpen => {
              
                let count = self.success_count.fetch_add(1, Ordering::SeqCst);
                count % 10 == 0
            }
        }
    }
}

// test

#[test]
fn test_initial_state() {
    let cb = CircuitBreaker::new();
    assert_eq!(cb.get_state(), CircuitState::Closed);
}

#[test]
fn test_open_after_failures() {
    let cb = CircuitBreaker::new();

    for _ in 0..5 {
        cb.record_failure();
    }

    assert_eq!(cb.get_state(), CircuitState::Open);
}

#[test]
fn test_block_when_open() {
    let cb = CircuitBreaker::new();

    for _ in 0..5 {
        cb.record_failure();
    }

    assert_eq!(cb.can_pass(), false);
}

#[test]
fn test_half_open_after_timeout() {
    let cb = CircuitBreaker::new();

    for _ in 0..5 {
        cb.record_failure();
    }

    std::thread::sleep(std::time::Duration::from_secs(31));

    assert_eq!(cb.get_state(), CircuitState::HalfOpen);
}

#[test]
fn test_recovery_to_closed() {
    let cb = CircuitBreaker::new();

    for _ in 0..5 {
        cb.record_failure();
    }

    std::thread::sleep(std::time::Duration::from_secs(31));

    cb.record_success();

    assert_eq!(cb.get_state(), CircuitState::Closed);
}
