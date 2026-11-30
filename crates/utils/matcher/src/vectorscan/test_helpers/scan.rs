use crate::vectorscan::ffi::{
    HS_MODE_BLOCK, HS_SCAN_TERMINATED, HS_SUCCESS, hs_alloc_scratch, hs_compile,
    hs_compile_error_t, hs_database_t, hs_free_compile_error, hs_free_database, hs_free_scratch,
    hs_scan, hs_scratch_t,
};
use regex::bytes::RegexBuilder;
use std::ffi::{CStr, CString, c_char, c_int, c_uint, c_ulonglong, c_void};
use std::io::{Error, ErrorKind, Result};
use std::ptr::{from_mut, null, null_mut};

pub struct EngineReport {
    pub vectorscan: Vec<usize>,
    pub regex: Vec<usize>,
}

pub fn scan_with_engines(pattern: &str, input: &[u8]) -> Result<EngineReport> {
    Ok(EngineReport {
        vectorscan: scan_vectorscan(pattern, input)?,
        regex: scan_regex(pattern, input)?,
    })
}

fn scan_regex(pattern: &str, input: &[u8]) -> Result<Vec<usize>> {
    let regex = RegexBuilder::new(pattern)
        .unicode(false)
        .build()
        .map_err(|err| Error::new(ErrorKind::InvalidInput, format!("regex compile: {err}")))?;
    Ok(regex.find_iter(input).map(|m| m.end()).collect())
}

fn scan_vectorscan(pattern: &str, input: &[u8]) -> Result<Vec<usize>> {
    let database = VectorscanDatabase::compile(pattern)?;
    if input.is_empty() {
        return Ok(Vec::new());
    }
    let length = c_uint::try_from(input.len()).map_err(|_| {
        Error::new(ErrorKind::InvalidInput, "input length exceeds Vectorscan block scan limit")
    })?;
    let scratch = VectorscanScratch::alloc(database.0)?;
    let mut matches: Vec<usize> = Vec::new();
    let mut handler: &mut dyn FnMut(usize) = &mut |end| matches.push(end);
    let ctx = from_mut(&mut handler).cast::<c_void>();
    let rc = unsafe {
        hs_scan(
            database.0,
            input.as_ptr().cast::<c_char>(),
            length,
            0,
            scratch.0,
            Some(trampoline),
            ctx,
        )
    };
    if rc != HS_SUCCESS as c_int && rc != HS_SCAN_TERMINATED {
        return Err(Error::other(format!("hs_scan failed: {rc}")));
    }
    Ok(matches)
}

unsafe extern "C" fn trampoline(
    _id: c_uint,
    _from: c_ulonglong,
    to: c_ulonglong,
    _flags: c_uint,
    ctx: *mut c_void,
) -> c_int {
    let handler = unsafe { &mut *ctx.cast::<&mut dyn FnMut(usize)>() };
    handler(to as usize);
    0
}

struct VectorscanDatabase(*mut hs_database_t);

impl Drop for VectorscanDatabase {
    fn drop(&mut self) {
        unsafe { hs_free_database(self.0) };
    }
}

impl VectorscanDatabase {
    fn compile(pattern: &str) -> Result<Self> {
        let expression = CString::new(pattern).map_err(|_| {
            Error::new(ErrorKind::InvalidInput, "pattern contains interior NUL byte")
        })?;
        let mut database: *mut hs_database_t = null_mut();
        let mut compile_error: *mut hs_compile_error_t = null_mut();
        let rc = unsafe {
            hs_compile(
                expression.as_ptr(),
                0,
                HS_MODE_BLOCK,
                null(),
                &mut database,
                &mut compile_error,
            )
        };
        if rc != HS_SUCCESS as c_int {
            let message = unsafe { compile_error_message(compile_error) };
            unsafe { hs_free_compile_error(compile_error) };
            return Err(Error::other(format!("hs_compile failed ({rc}): {message}")));
        }
        if database.is_null() {
            return Err(Error::other("hs_compile returned null database"));
        }
        Ok(Self(database))
    }
}

struct VectorscanScratch(*mut hs_scratch_t);

impl Drop for VectorscanScratch {
    fn drop(&mut self) {
        unsafe { hs_free_scratch(self.0) };
    }
}

impl VectorscanScratch {
    fn alloc(database: *const hs_database_t) -> Result<Self> {
        let mut scratch: *mut hs_scratch_t = null_mut();
        let rc = unsafe { hs_alloc_scratch(database, &mut scratch) };
        if rc != HS_SUCCESS as c_int {
            return Err(Error::other(format!("hs_alloc_scratch failed: {rc}")));
        }
        if scratch.is_null() {
            return Err(Error::other("hs_alloc_scratch returned null"));
        }
        Ok(Self(scratch))
    }
}

unsafe fn compile_error_message(error: *const hs_compile_error_t) -> String {
    if error.is_null() {
        return "unknown".to_owned();
    }
    let message = unsafe { (*error).message };
    if message.is_null() {
        return "unknown".to_owned();
    }
    unsafe { CStr::from_ptr(message) }.to_string_lossy().into_owned()
}
