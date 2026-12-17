/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

//! `&[u8]` arguments are passed from Go to Rust as `ForeignBytes` (pointer + length),
//! borrowing the Go slice for the duration of the call instead of copying it.
//!
//! The same API is exported twice: with proc-macros taking `&[u8]`, and from
//! `borrowed_bytes.udl` taking `[ByRef] bytes` (the `udl_` / `Udl` names).

use std::sync::{Arc, Mutex};

uniffi::include_scaffolding!("borrowed_bytes");

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum BorrowedBytesError {
    #[error("Empty")]
    Empty,
}

#[uniffi::export]
pub fn borrowed_len(data: &[u8]) -> u32 {
    data.len() as u32
}

#[uniffi::export]
pub fn borrowed_sum(data: &[u8]) -> u64 {
    data.iter().map(|b| *b as u64).sum()
}

#[uniffi::export]
pub fn borrowed_copy(data: &[u8]) -> Vec<u8> {
    data.to_vec()
}

/// Mixes borrowed and owned byte arguments in a single call.
#[uniffi::export]
pub fn borrowed_concat(prefix: &[u8], middle: Vec<u8>, suffix: &[u8]) -> Vec<u8> {
    [prefix, middle.as_slice(), suffix].concat()
}

#[uniffi::export]
pub fn borrowed_first(data: &[u8]) -> Result<u8, BorrowedBytesError> {
    data.first().copied().ok_or(BorrowedBytesError::Empty)
}

#[derive(uniffi::Object)]
pub struct ByteCounter {
    total: Mutex<u64>,
}

#[uniffi::export]
impl ByteCounter {
    #[uniffi::constructor]
    pub fn new(initial: &[u8]) -> Arc<Self> {
        Arc::new(Self {
            total: Mutex::new(initial.len() as u64),
        })
    }

    pub fn add(&self, data: &[u8]) -> u64 {
        let mut total = self.total.lock().unwrap();
        *total += data.len() as u64;
        *total
    }

    pub fn total(&self) -> u64 {
        *self.total.lock().unwrap()
    }
}

// The UDL half: declared in `borrowed_bytes.udl`.

#[derive(Debug, thiserror::Error)]
pub enum UdlBorrowedBytesError {
    #[error("Empty")]
    Empty,
}

pub fn udl_borrowed_len(data: &[u8]) -> u32 {
    data.len() as u32
}

pub fn udl_borrowed_sum(data: &[u8]) -> u64 {
    data.iter().map(|b| *b as u64).sum()
}

pub fn udl_borrowed_copy(data: &[u8]) -> Vec<u8> {
    data.to_vec()
}

pub fn udl_borrowed_concat(prefix: &[u8], middle: Vec<u8>, suffix: &[u8]) -> Vec<u8> {
    [prefix, middle.as_slice(), suffix].concat()
}

pub fn udl_borrowed_first(data: &[u8]) -> Result<u8, UdlBorrowedBytesError> {
    data.first().copied().ok_or(UdlBorrowedBytesError::Empty)
}

pub struct UdlByteCounter {
    total: Mutex<u64>,
}

impl UdlByteCounter {
    pub fn new(initial: &[u8]) -> Self {
        Self {
            total: Mutex::new(initial.len() as u64),
        }
    }

    pub fn add(&self, data: &[u8]) -> u64 {
        let mut total = self.total.lock().unwrap();
        *total += data.len() as u64;
        *total
    }

    pub fn total(&self) -> u64 {
        *self.total.lock().unwrap()
    }
}
