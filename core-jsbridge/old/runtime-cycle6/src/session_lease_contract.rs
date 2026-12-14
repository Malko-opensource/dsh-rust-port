// Generated from the identical Session lease contracts of the two storage providers.
pub const LEASE_FILENAME: &str = "session.lock";
#[cfg(unix)] pub const RETRIES: usize = 3;
#[cfg(unix)] pub const DIRECTORY_MODE: u32 = 448;
#[cfg(windows)] pub const SEMAPHORE_PREFIX: &str = "Local\\dsh-session-lock-";
#[cfg(windows)] pub const INITIAL: i32 = 1;
#[cfg(windows)] pub const MAXIMUM: i32 = 1;
#[cfg(windows)] pub const WAIT_MS: u32 = 0;
#[cfg(windows)] pub const RELEASE: i32 = 1;
#[cfg(windows)] pub const ACQUIRED: u32 = 0;
#[cfg(windows)] pub const TIMED_OUT: u32 = 258;
