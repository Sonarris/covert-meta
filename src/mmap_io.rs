use std::fs::File;
use std::io::{Error, ErrorKind, Result};
use std::os::fd::AsRawFd;
use std::{ptr, slice};

extern "C" {
    fn mmap(addr: *mut u8, len: usize, prot: i32, flags: i32, fd: i32, offset: isize) -> *mut u8;
    fn munmap(addr: *mut u8, len: usize) -> i32;
}

pub struct MmapRegion { ptr: *mut u8, len: usize }

impl MmapRegion {
    pub fn open(file: &File) -> Result<Self> {
        let len = usize::try_from(file.metadata()?.len()).map_err(|_| Error::new(ErrorKind::InvalidData, "file overflows usize"))?;
        if len == 0 { return Ok(Self { ptr: ptr::null_mut(), len: 0 }); }
        let ptr = unsafe { mmap(ptr::null_mut(), len, 1, 2, file.as_raw_fd(), 0) };
        if ptr == usize::MAX as *mut u8 || ptr.is_null() { return Err(Error::last_os_error()); }
        Ok(Self { ptr, len })
    }
    pub fn as_slice(&self) -> &[u8] {
        if self.len == 0 { &[] } else { unsafe { slice::from_raw_parts(self.ptr, self.len) } }
    }
}

impl Drop for MmapRegion {
    fn drop(&mut self) { if self.len > 0 && !self.ptr.is_null() { unsafe { munmap(self.ptr, self.len); } } }
}
