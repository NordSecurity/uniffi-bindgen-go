/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

//! `Box<T>` crosses the FFI exactly like `T`, but UniFFI's bindgen mishandles it in two places:
//! it doesn't register the types nested in a boxed compound type, and it panics on a boxed error
//! type. Both are worked around in the Go bindgen.

use std::collections::HashMap;
use std::sync::Arc;

uniffi::setup_scaffolding!("boxed_types");

// `u32`, `i16` and `i8` must only be used inside of a `Box` in this crate: the bug was that
// nothing else made the bindgen generate their converters.

#[uniffi::export]
pub fn boxed_vec_sum(values: Box<Vec<u32>>) -> u64 {
    values.iter().map(|v| *v as u64).sum()
}

#[uniffi::export]
pub fn boxed_map_sum(values: Box<HashMap<String, i16>>) -> i64 {
    values.values().map(|v| *v as i64).sum()
}

#[uniffi::export]
pub fn boxed_optional_vec(values: Box<Option<Vec<i8>>>) -> Box<Option<Vec<i8>>> {
    values
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum BoxedError {
    #[error("Empty")]
    Empty,
    #[error("TooLong: {len} > {max}")]
    TooLong { len: u64, max: u64 },
}

fn check(name: &str) -> Result<(), Box<BoxedError>> {
    const MAX: u64 = 8;
    match name.len() as u64 {
        0 => Err(Box::new(BoxedError::Empty)),
        len if len > MAX => Err(Box::new(BoxedError::TooLong { len, max: MAX })),
        _ => Ok(()),
    }
}

#[uniffi::export]
pub fn boxed_error_greet(name: String) -> Result<String, Box<BoxedError>> {
    check(&name)?;
    Ok(format!("Hello, {name}"))
}

#[derive(uniffi::Object)]
pub struct BoxedErrorGreeter {
    name: String,
}

#[uniffi::export]
impl BoxedErrorGreeter {
    #[uniffi::constructor]
    pub fn new(name: String) -> Result<Arc<Self>, Box<BoxedError>> {
        check(&name)?;
        Ok(Arc::new(Self { name }))
    }

    pub fn greet(&self, greeting: String) -> Result<String, Box<BoxedError>> {
        check(&greeting)?;
        Ok(format!("{greeting}, {}", self.name))
    }
}
