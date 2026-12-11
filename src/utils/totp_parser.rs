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

use anyhow::Result;
use totp_rs::{Builder, Secret, Totp};

use super::config::PPM_WEB_ACCOUNT_NAME;

pub trait TotpParser {
    fn parse<T: AsRef<str>>(value: T) -> Result<Totp>;
}

impl TotpParser for Totp {
    fn parse<T: AsRef<str>>(value: T) -> Result<Totp> {
        let value = value.as_ref();
        if let Ok(totp) = Totp::from_url(value) {
            Ok(totp)
        } else if let Ok(secret) = Secret::try_from_base32(value) {
            Ok(Builder::new()
                .with_account_name(PPM_WEB_ACCOUNT_NAME)
                .with_secret(secret)
                .build()?)
        } else {
            Ok(Builder::new()
                .with_account_name(PPM_WEB_ACCOUNT_NAME)
                .with_secret(Secret::new(value.as_bytes().into()))
                .build()?)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test]
    fn parse_totp() -> Result<()> {
        let mut totp = Totp::parse("1234123412341234")?;
        assert_eq!(
            totp.secret().to_base32().as_str(),
            "GEZDGNBRGIZTIMJSGM2DCMRTGQ"
        );

        totp = Totp::parse("otpauth://totp/PPM?secret=GEZDGNBRGIZTIMJSGM2DCMRTGQ")?;
        assert_eq!(
            totp.secret().to_base32().as_str(),
            "GEZDGNBRGIZTIMJSGM2DCMRTGQ"
        );
        Ok(())
    }
}
