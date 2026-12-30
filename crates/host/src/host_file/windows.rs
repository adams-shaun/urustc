// SPDX-License-Identifier: Apache-2.0
//! Files on Windows, whose C library reads paths in the system's code page
//! and changes line ends. The standard library does neither.

use super::{HostStat, zeroed_window};
use std::ffi::{CStr, c_int};
use std::fs::File;
use std::io::{Error, Read, Write};
use std::mem::MaybeUninit;
use std::os::windows::fs::MetadataExt;

/// No call of Windows is interrupted.
pub(super) const EINTR: c_int = c_int::MIN;
/// `ERROR_IO_DEVICE`.
pub const EIO: c_int = 1117;

/// The path that a C string of UTF-8 names.
fn named(path: &CStr) -> Option<&str> {
    path.to_str().ok()
}

/// What the C library's `stat` says that the compiler uses. A file has no
/// number there, so two names of one file are two files.
pub fn stat_path(path: &CStr) -> Option<HostStat> {
    const FOLDER: u32 = 0o040_755;
    const REGULAR: u32 = 0o100_644;
    let metadata = std::fs::metadata(named(path)?).ok()?;
    // From 1601 in units of 100 ns to 1970 in seconds.
    let seconds = |time: u64| (time / 10_000_000) as i64 - 11_644_473_600;
    let nanoseconds = |time: u64| (time % 10_000_000 * 100) as i64;
    let (read, written) = (metadata.last_access_time(), metadata.last_write_time());
    Some(HostStat {
        links: 1,
        mode: if metadata.is_dir() { FOLDER } else { REGULAR },
        size: metadata.len() as i64,
        times: [
            seconds(read),
            nanoseconds(read),
            seconds(written),
            nanoseconds(written),
            seconds(written),
            nanoseconds(written),
        ],
        ..HostStat::default()
    })
}

#[inline]
pub fn open_read_only(path: &CStr) -> Option<File> {
    File::open(named(path)?).ok()
}

/// Windows has no files whose opening waits for another process.
#[inline]
pub fn open_nonblocking_read(path: &CStr) -> Option<File> {
    open_read_only(path)
}

/// One read into an uninitialized window, with the system's error.
#[inline]
pub(super) fn read_once(mut file: &File, output: &mut [MaybeUninit<u8>]) -> Result<usize, c_int> {
    file.read(zeroed_window(output))
        .map_err(|error| error.raw_os_error().unwrap_or(EIO))
}

/// The system's text for an error, with a terminator, which `storage` has
/// room for. The result is the text's length and the next window size. When a
/// message does not fit, its contents are not published.
pub fn errno_window(code: c_int, storage: &mut [u8]) -> (usize, usize) {
    let window = storage.len().checked_sub(1).expect("missing terminator");
    let message = Error::from_raw_os_error(code).to_string();
    let text = message.split(" (os error").next().unwrap_or_default();
    if text.len() > window {
        return (0, text.len());
    }
    storage[..text.len()].copy_from_slice(text.as_bytes());
    storage[text.len()] = 0;
    (text.len(), window)
}

/// Stores where a symbolic link leads, as far as there is room. The length
/// is negative if `path` is no link.
#[inline]
pub fn read_link(path: &CStr, target: &mut [u8]) -> isize {
    let link = named(path).and_then(|path| std::fs::read_link(path).ok());
    let Some(link) = link.as_ref().and_then(|link| link.to_str()) else {
        return -1;
    };
    let length = link.len().min(target.len());
    target[..length].copy_from_slice(&link.as_bytes()[..length]);
    length as isize
}

/// Owns a file open for writing, or nothing after a failure. The compiler
/// releases its pending buffer before explicitly closing this handle.
pub struct OutputDescriptor(Option<File>);

impl OutputDescriptor {
    #[inline]
    pub fn create(path: &CStr) -> Self {
        Self(named(path).and_then(|path| File::create(path).ok()))
    }

    #[inline]
    pub fn is_open(&self) -> bool {
        self.0.is_some()
    }

    /// One write with no retry: how much was written, or a negative number.
    #[inline]
    pub fn write_once(&self, bytes: &[u8]) -> isize {
        let written = self.0.as_ref().map(|mut file| file.write(bytes));
        match written {
            Some(Ok(count)) => count as isize,
            _ => -1,
        }
    }

    /// The first segment alone: what is left of both goes by another write.
    #[inline]
    pub fn write_pair(&self, first: &[u8], second: &[u8]) -> isize {
        self.write_once(if first.is_empty() { second } else { first })
    }

    /// Gives the file up. Windows tells of no failure here.
    #[inline]
    pub fn close(&mut self) -> bool {
        self.0.take().is_some()
    }
}

/// Nothing to do: on Windows a file's name says whether it is a program.
#[inline(always)]
pub fn make_executable(_: &CStr) -> c_int {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    fn place(name: &str) -> CString {
        let path = std::env::temp_dir().join(format!("urc-{name}-{}", std::process::id()));
        CString::new(path.to_str().expect("a name")).expect("a name")
    }

    #[test]
    fn bytes_come_back_as_they_were_written() {
        let path = place("wörter");
        let mut output = OutputDescriptor::create(&path);
        assert_eq!(output.write_once(b"a\n"), 2);
        assert_eq!(output.write_pair(b"\x1a", b"left"), 1);
        assert!(output.close() && !output.close() && !output.is_open());
        assert_eq!(output.write_once(b"late"), -1);

        let record = stat_path(&path).expect("a file");
        assert_eq!((record.mode & 0o170_000, record.size), (0o100_000, 3));
        assert!(record.times[2] > 1_700_000_000);
        let file = open_read_only(&path).expect("a file");
        let mut window = [MaybeUninit::uninit(); 8];
        assert_eq!(
            super::super::fill_prefix(&file, &mut window),
            Ok(&b"a\n\x1a"[..])
        );
        assert_eq!(read_link(&path, &mut [0; 8]), -1);
        // The name of an open file stays until it is closed.
        drop(file);
        std::fs::remove_file(named(&path).expect("a name")).expect("the file");
        assert!(stat_path(&path).is_none() && open_nonblocking_read(&path).is_none());
    }

    #[test]
    fn a_message_that_does_not_fit_asks_for_its_room() {
        let mut storage = [1; 200];
        let (length, window) = errno_window(2, &mut storage);
        assert!(length > 8 && window == 199 && storage[length] == 0);
        assert_eq!(errno_window(2, &mut storage[..8]), (0, length));
    }
}
