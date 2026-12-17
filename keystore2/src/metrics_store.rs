// Copyright 2021, The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Stubbed metrics store module for recovery.

use crate::operation::Outcome;
use android_hardware_security_keymint::aidl::android::hardware::security::keymint::{
    KeyParameter::KeyParameter, KeyPurpose::KeyPurpose, SecurityLevel::SecurityLevel,
};
use anyhow::Result;
use std::sync::LazyLock;

/// The Keystore2KeysPerUid atom should be emitted for the top X UIDs with a key count > Y.
/// This constant is X.
pub const KEYS_PER_UID_MAX_UIDS: usize = 10;

/// The Keystore2KeysPerUid atom should be emitted for the top X UIDs with a key count > Y.
/// This constant is Y.
pub const KEYS_PER_UID_MIN_KEY_COUNT: usize = 5;

/// Singleton for MetricsStore.
pub static METRICS_STORE: LazyLock<MetricsStore> = LazyLock::new(Default::default);

/// Dummy MetricsStore for recovery.
#[derive(Default, Debug)]
pub struct MetricsStore;

/// Stubbed key creation event logger.
pub fn log_key_creation_event_stats<U>(
    _sec_level: SecurityLevel,
    _key_params: &[KeyParameter],
    _result: &Result<U>,
) {
}

/// Stubbed key operation event logger.
pub fn log_key_operation_event_stats(
    _sec_level: SecurityLevel,
    _key_purpose: KeyPurpose,
    _op_params: &[KeyParameter],
    _op_outcome: &Outcome,
    _key_upgraded: bool,
) {
}

/// Stubbed crash count updater.
pub fn update_keystore_crash_sysprop() {}
