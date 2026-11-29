use crate::vectorscan::ffi::{hs_alloc_scratch, hs_database_t, hs_free_scratch, hs_scratch_t};
use crate::vectorscan::runtime::status::check;
use std::cell::RefCell;
use std::io::{Error, Result};
use std::ptr;

pub struct Scratch(*mut hs_scratch_t);

impl Drop for Scratch {
    fn drop(&mut self) {
        unsafe {
            hs_free_scratch(self.0);
        }
    }
}

thread_local! {
    static SCRATCHES: RefCell<Vec<(*const hs_database_t, Scratch)>> = const {
        RefCell::new(Vec::new())
    };
}

pub fn with_scratch<T>(
    database: *const hs_database_t,
    scan: impl FnOnce(*mut hs_scratch_t) -> T,
) -> Result<T> {
    SCRATCHES.with(|cell| {
        let mut scratches = cell.borrow_mut();
        let scratch_ptr = match scratches.iter().find(|(db, _)| *db == database) {
            Some((_, scratch)) => scratch.0,
            None => {
                let scratch = alloc_scratch(database)?;
                let ptr = scratch.0;
                scratches.push((database, scratch));
                ptr
            }
        };
        Ok(scan(scratch_ptr))
    })
}

fn alloc_scratch(database: *const hs_database_t) -> Result<Scratch> {
    let mut scratch: *mut hs_scratch_t = ptr::null_mut();
    let rc = unsafe { hs_alloc_scratch(database, &mut scratch) };
    check("hs_alloc_scratch", rc, &[])?;
    if scratch.is_null() {
        return Err(Error::other("hs_alloc_scratch returned null"));
    }
    Ok(Scratch(scratch))
}
