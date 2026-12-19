#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod other;

#[cfg(target_os = "macos")]
pub use macos::os_name;
#[cfg(target_os = "windows")]
pub use windows::os_name;
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub use other::os_name;
