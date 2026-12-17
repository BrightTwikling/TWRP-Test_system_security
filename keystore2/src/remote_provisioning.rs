// Copyright 2020, The Android Open Source Project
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

//! Stubbed remote provisioning implementation for recovery.

use android_hardware_security_keymint::aidl::android::hardware::security::keymint::{
    AttestationKey::AttestationKey, KeyParameter::KeyParameter, SecurityLevel::SecurityLevel,
};
use android_system_keystore2::aidl::android::system::keystore2::KeyDescriptor::KeyDescriptor;
use anyhow::Result;

use crate::utils::AppUid;

/// Stubbed RemProvState for recovery.
#[derive(Default)]
pub struct RemProvState {
    #[allow(dead_code)]
    security_level: SecurityLevel,
}

impl RemProvState {
    /// Creates a RemProvState struct.
    pub fn new(security_level: SecurityLevel) -> Self {
        Self { security_level }
    }

    /// Always returns `Ok(None)` in recovery so Keystore falls back to default attestation.
    pub fn get_rkpd_attestation_key_and_certs(
        &self,
        _key: &KeyDescriptor,
        _caller_uid: AppUid,
        _params: &[KeyParameter],
    ) -> Result<Option<(AttestationKey, Vec<u8>)>> {
        Ok(None)
    }
}
