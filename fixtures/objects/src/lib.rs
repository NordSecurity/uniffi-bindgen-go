/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

use crossbeam::channel::{Receiver, Sender};
use once_cell::sync::Lazy;
use std::sync::{Arc, Mutex};

static RECEIVER_COUNT: Lazy<Mutex<i32>> = Lazy::new(|| Mutex::new(0));

#[derive(Debug, thiserror::Error)]
pub enum ObjectError {
    #[error("InvalidOperation")]
    InvalidOperation,
}

pub struct Object0 {}

impl Object0 {
    pub fn new() -> Object0 {
        return Object0 {};
    }

    pub fn new_custom() -> Object0 {
        return Object0 {};
    }
}

// An async function returning a struct that can throw.
#[uniffi::export]
pub async fn fallible_object0_async(do_fail: bool) -> Result<Arc<Object0>, ObjectError> {
    if do_fail {
        Err(ObjectError::InvalidOperation)
    } else {
        Ok(Arc::new(Object0::new()))
    }
}

// An async function returning a RustBuffer-backed value that can throw.
#[uniffi::export]
pub async fn fallible_string_async(do_fail: bool) -> Result<String, ObjectError> {
    if do_fail {
        Err(ObjectError::InvalidOperation)
    } else {
        Ok("all-good".to_string())
    }
}

pub struct Object1 {
    message: String,
}

impl Object1 {
    pub fn new(message: String) -> Object1 {
        return Object1 { message };
    }

    pub fn new_custom(message: String) -> Object1 {
        return Object1 { message };
    }

    pub fn get_message(&self) -> String {
        self.message.clone()
    }
}

pub struct FallibleObject0 {}

impl FallibleObject0 {
    pub fn new() -> Result<FallibleObject0, ObjectError> {
        Err(ObjectError::InvalidOperation)
    }

    pub fn new_custom() -> Result<FallibleObject0, ObjectError> {
        Err(ObjectError::InvalidOperation)
    }
}

pub struct FallibleObject1 {
    message: String,
}

impl FallibleObject1 {
    pub fn new(message: String) -> Result<FallibleObject1, ObjectError> {
        if message.is_empty() {
            Err(ObjectError::InvalidOperation)
        } else {
            Ok(FallibleObject1 { message })
        }
    }

    pub fn new_custom(message: String) -> Result<FallibleObject1, ObjectError> {
        if message.is_empty() {
            Err(ObjectError::InvalidOperation)
        } else {
            Ok(FallibleObject1 { message })
        }
    }

    pub fn get_message(&self) -> String {
        self.message.clone()
    }
}

pub struct SignalReceiver {
    sender: Sender<()>,
    receiver: Receiver<()>,
}

impl SignalReceiver {
    pub fn receive_signal(&self) {
        self.sender.send(()).unwrap();
        self.receiver.recv().unwrap();
        self.sender.send(()).unwrap();
    }

    pub fn heart_beat(&self) -> String {
        "whoosh".to_string()
    }
}

impl Drop for SignalReceiver {
    fn drop(&mut self) {
        *RECEIVER_COUNT.lock().unwrap() -= 1;
    }
}

pub struct SignalSender {
    sender: Sender<()>,
    receiver: Receiver<()>,
}

impl SignalSender {
    pub fn send_signal(&self) {
        self.sender.send(()).unwrap();
    }

    pub fn wait_for_receiver_to_appear(&self) {
        self.receiver.recv().unwrap();
    }

    pub fn wait_for_receiver_to_disappear(&self) {
        self.receiver.recv().unwrap();
    }
}

pub struct Channel {
    pub sender: Arc<SignalSender>,
    pub receiver: Arc<SignalReceiver>,
}

pub fn create_channel() -> Channel {
    let (tx1, rx1) = crossbeam::channel::unbounded::<()>();
    let (tx2, rx2) = crossbeam::channel::unbounded::<()>();

    let receiver = SignalReceiver {
        sender: tx2,
        receiver: rx1,
    };

    let sender = SignalSender {
        sender: tx1,
        receiver: rx2,
    };

    *RECEIVER_COUNT.lock().unwrap() += 1;

    Channel {
        sender: Arc::new(sender),
        receiver: Arc::new(receiver),
    }
}

pub fn create_fallible_object1(message: String) -> Result<Arc<FallibleObject1>, ObjectError> {
    FallibleObject1::new(message).map(|o| Arc::new(o))
}

pub fn return_object1(object: Arc<Object1>) -> Arc<Object1> {
    object
}

fn get_live_receiver_count() -> i32 {
    *RECEIVER_COUNT.lock().unwrap()
}

/// A trait that can only be implemented on the foreign (Go) side.
#[uniffi::export(foreign)]
pub trait Greeter: Send + Sync {
    fn greet(&self, name: String) -> String;
}

#[uniffi::export]
pub fn greet_with(greeter: Arc<dyn Greeter>, name: String) -> String {
    greeter.greet(name)
}

/// Hands a foreign-implemented trait object back to the foreign side.
#[uniffi::export]
pub fn roundtrip_greeter(greeter: Arc<dyn Greeter>) -> Arc<dyn Greeter> {
    greeter
}

/// A trait that can be implemented both in Rust and on the foreign side.
#[uniffi::export(rust, foreign)]
pub trait Shouter: Send + Sync {
    fn shout(&self, message: String) -> String;
}

struct RustShouter;

impl Shouter for RustShouter {
    fn shout(&self, message: String) -> String {
        format!("{}!", message.to_uppercase())
    }
}

#[uniffi::export]
pub fn rust_shouter() -> Arc<dyn Shouter> {
    Arc::new(RustShouter)
}

#[uniffi::export]
pub fn shout_with(shouter: Arc<dyn Shouter>, message: String) -> String {
    shouter.shout(message)
}

// `excluded_function`, `find_excluded_record`, `ExcludedRecord` and
// `PartiallyExcluded.excluded_method` are left out of the generated bindings by `exclude` in
// this crate's uniffi.toml.

#[uniffi::export]
pub fn excluded_function() {}

#[derive(uniffi::Record)]
pub struct ExcludedRecord {
    pub value: u32,
}

#[uniffi::export]
pub fn find_excluded_record() -> Option<ExcludedRecord> {
    None
}

#[derive(uniffi::Object)]
pub struct PartiallyExcluded;

#[uniffi::export]
impl PartiallyExcluded {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self)
    }

    pub fn kept_method(&self) -> bool {
        true
    }

    pub fn excluded_method(&self) {}
}

include!(concat!(env!("OUT_DIR"), "/objects.uniffi.rs"));
