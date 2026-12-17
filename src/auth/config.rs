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

use anyhow::{Result, anyhow};
use dirs::{config_local_dir, home_dir};
use std::{env, path::PathBuf};
use tokio::fs;

pub const PPM_WEB_AUTH_ENVVAR: &str = "PPM_AUTH";
pub const PPM_WEB_ACCOUNT_NAME: &str = "PPM";

#[tracing::instrument(level = "debug", err)]
pub async fn get_auth_key() -> Result<String> {
    if let Some(env) = env::var(PPM_WEB_AUTH_ENVVAR)
        .ok()
        .filter(|env| !env.is_empty())
    {
        Ok(env)
    } else if let Some(path) = config_local_dir()
        .map(|f| f.join(["partner", "ppm-web.key"].iter().collect::<PathBuf>()))
        .filter(|f| f.exists())
    {
        Ok(fs::read_to_string(path).await?)
    } else if let Some(path) = [home_dir(), env::current_dir().ok()]
        .into_iter()
        .filter_map(|f| f.map(|f| f.join(".ppm-web.key")))
        .find(|f| f.exists())
    {
        Ok(fs::read_to_string(path).await?)
    } else {
        Err(anyhow!("no authentication key found"))
    }
}

#[cfg(test)]
mod tests {
    use crate::utils::{MkTemp, OnDrop};

    use super::*;

    #[tokio::test]
    async fn test_get_auth_key() -> Result<()> {
        let temp_dir = MkTemp::dir("test_get_auth_key")?;
        let auth = env::var(PPM_WEB_AUTH_ENVVAR).ok();
        let cwd = env::current_dir()?;
        let _guard = OnDrop::new(move || {
            match auth {
                Some(auth) => unsafe { env::set_var(PPM_WEB_AUTH_ENVVAR, auth) },
                None => unsafe { env::remove_var(PPM_WEB_AUTH_ENVVAR) },
            };
            env::set_current_dir(cwd).unwrap();
        });

        unsafe { env::set_var(PPM_WEB_AUTH_ENVVAR, "test") };
        assert_eq!(get_auth_key().await?, String::from("test"));

        unsafe { env::remove_var(PPM_WEB_AUTH_ENVVAR) };
        env::set_current_dir(temp_dir.as_path())?;
        fs::write(temp_dir.as_path().join(".ppm-web.key"), b"my_secret_key").await?;
        assert_eq!(get_auth_key().await?, String::from("my_secret_key"));

        Ok(())
    }
}
