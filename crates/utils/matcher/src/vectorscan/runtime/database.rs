use crate::vectorscan::ffi::{
    HS_SCAN_TERMINATED, hs_database_t, hs_deserialize_database, hs_free_database, hs_scan,
};
use crate::vectorscan::runtime::scratch::with_scratch;
use crate::vectorscan::runtime::status::check;
use std::ffi::{c_char, c_int, c_uint, c_ulonglong, c_void};
use std::io::{Error, ErrorKind, Result};
use std::ptr::{from_mut, null_mut};

pub struct Database(*mut hs_database_t);

unsafe impl Send for Database {}
unsafe impl Sync for Database {}

impl Drop for Database {
    fn drop(&mut self) {
        unsafe {
            hs_free_database(self.0);
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Match {
    pub id: u32,
    pub to: u64,
}

impl Database {
    pub fn deserialize(bytes: &[u8]) -> Result<Database> {
        let mut database: *mut hs_database_t = null_mut();
        let rc = unsafe {
            hs_deserialize_database(bytes.as_ptr().cast::<c_char>(), bytes.len(), &mut database)
        };
        check("hs_deserialize_database", rc, &[])?;
        if database.is_null() {
            return Err(Error::other("hs_deserialize_database returned null"));
        }
        Ok(Database(database))
    }

    pub fn scan_collect(&self, input: &[u8]) -> Result<Vec<Match>> {
        let mut matches = Vec::new();
        self.scan(input, |m| {
            matches.push(m);
            true
        })?;
        Ok(matches)
    }

    pub fn scan<F>(&self, input: &[u8], mut on_match: F) -> Result<()>
    where
        F: FnMut(Match) -> bool,
    {
        if input.is_empty() {
            return Ok(());
        }
        let length = c_uint::try_from(input.len()).map_err(|_| {
            Error::new(ErrorKind::InvalidInput, "input length exceeds Vectorscan block scan limit")
        })?;

        let mut handler: &mut dyn FnMut(Match) -> bool = &mut on_match;
        let ctx = from_mut(&mut handler).cast::<c_void>();

        let rc = with_scratch(self.0, |scratch| unsafe {
            hs_scan(
                self.0,
                input.as_ptr().cast::<c_char>(),
                length,
                0,
                scratch,
                Some(trampoline),
                ctx,
            )
        })?;

        check("hs_scan", rc, &[HS_SCAN_TERMINATED])
    }
}

unsafe extern "C" fn trampoline(
    id: c_uint,
    _from: c_ulonglong,
    to: c_ulonglong,
    _flags: c_uint,
    ctx: *mut c_void,
) -> c_int {
    let handler = unsafe { &mut *ctx.cast::<&mut dyn FnMut(Match) -> bool>() };
    let keep_going = handler(Match { id, to });
    if keep_going { 0 } else { 1 }
}
