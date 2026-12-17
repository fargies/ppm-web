/*
 ** Copyright (C) 2025 Sylvain Fargier
 **
 ** This software is provided 'as-is', without any express or implied
 ** warranty.  In no event will the authors be held liable for any damages
 ** arising from the use of this software.
 **
 ** Permission is granted to anyone to use this software for any purpose,
 ** including commercial applications, and to alter it and redistribute it
 ** freely, subject to the following restrictions:
 **
 ** 1. The origin of this software must not be misrepresented; you must not
 **    claim that you wrote the original software. If you use this software
 **    in a product, an acknowledgment in the product documentation would be
 **    appreciated but is not required.
 ** 2. Altered source versions must be plainly marked as such, and must not be
 **    misrepresented as being the original software.
 ** 3. This notice may not be removed or altered from any source distribution.
 **
 ** Author: Sylvain Fargier <fargier.sylvain@gmail.com>
 */

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// JWT claims sent to the client as a cookie
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct JwtClaims {
    /// token expiry unix-timestamp
    pub exp: u64,
    /// token not-valid-before unix-timestamp
    pub nbf: u64,
    /// token issued-at unix-timestamp
    pub iat: u64,
}

impl JwtClaims {
    pub fn new(duration: &Duration) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("failed to get timstamp")
            .as_secs();
        Self {
            iat: now,
            nbf: now,
            exp: now + duration.as_secs(),
        }
    }
}
