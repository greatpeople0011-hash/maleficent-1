use maleficent_core::{Error, Stop};
use std::time::{Duration, Instant};
#[test]
fn cancellation_crosses_worker_boundary() {
    let control = Stop::new(Instant::now() + Duration::from_secs(30));
    let worker = control.clone();
    std::thread::spawn(move || control.cancel()).join().unwrap();
    assert_eq!(worker.check(), Err(Error::Cancelled));
}
#[test]
fn deadline_expires() {
    assert_eq!(Stop::new(Instant::now()).check(), Err(Error::Deadline));
}
