//! Steps the wall clock that the kernel and an in-process daemon read, through `kernel::test_clock`.

/// The stepped wall clock is process-wide, so the tests of one binary that step it run one at a time.
pub static CLOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// The wall-clock steps one test made; dropping it steps the clock back by their sum, so the next test of the binary starts from the system clock.
#[derive(Default)]
pub struct ClockSteps(i64);

impl ClockSteps {
    pub fn step(&mut self, by_ms: i64) {
        kernel::test_clock::step(by_ms);
        self.0 += by_ms;
    }
}

impl Drop for ClockSteps {
    fn drop(&mut self) {
        kernel::test_clock::step(-self.0);
    }
}
