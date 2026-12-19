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

/* some constructors are not used in this app */
#![allow(unused)]

use anyhow::{Context, Result, anyhow};
use colored::Colorize;
use jsonwebtoken::EncodingKey;
use qrcode::{QrCode, render::unicode};
use salvo::jwt_auth::{ConstDecoder, CookieFinder, JwtAuth};
use std::{
    sync::{Arc, atomic::AtomicU64},
    time::Duration,
};
use tokio::io::{AsyncWrite, AsyncWriteExt};
use totp_rs::Totp;

use super::{AuthRoute, JwtClaims, RateLimiter, TokenRoute, TotpParser};

pub struct Authenticator {
    pub totp: Totp,
    pub jwt: JwtAuth<JwtClaims, ConstDecoder>,
    pub encoder: EncodingKey,
    /// Last totp token timestamp
    pub last: AtomicU64,
    /// Token validity
    pub duration: Duration,
    /// Token rate limiter
    pub limit: RateLimiter,
}

impl Authenticator {
    /**
     * create new [Authenticator] from its private key
     *
     * - `auth_key` parameter can be:
     *   - a valid `otpauth://totp/...` url
     *   - a valid base32 secret
     *   - a string with at least 16 bytes (20 recommended)
     *
     * It will be used to build the TOTP generator, its secret will also be used
     * to encode JWT tokens.
     */
    pub async fn new<T: AsRef<str>>(auth_key: T) -> Result<Arc<Self>> {
        let totp = Totp::parse(auth_key).context("parsing totp")?;

        Ok(Arc::new(Self {
            jwt: JwtAuth::new(
                ConstDecoder::from_secret(totp.secret().as_bytes())
                    .context("building jwt token")?,
            )
            .finders(vec![Box::new(CookieFinder::new("jwt_token"))])
            .force_passed(false),
            encoder: EncodingKey::from_secret(totp.secret().as_bytes())
                .context("building jwt encoding key")?,
            totp,
            last: AtomicU64::new(0),
            duration: Duration::from_hours(24 * 30),
            limit: RateLimiter::new(Duration::from_secs(10)),
        }))
    }

    /**
     * set JWT token duration
     */
    pub fn with_duration(mut self: Arc<Self>, duration: Duration) -> Arc<Self> {
        if let Some(auth) = Arc::get_mut(&mut self) {
            auth.duration = duration;
            self
        } else {
            panic!("constructor method called after use");
        }
    }

    /**
     * set rate-limit duration
     */
    pub fn with_rate_limit(mut self: Arc<Self>, duration: Duration) -> Arc<Self> {
        if let Some(auth) = Arc::get_mut(&mut self) {
            auth.limit = RateLimiter::new(duration);
            self
        } else {
            panic!("constructor method called after use");
        }
    }

    /**
     * access the internal secret.
     *
     * This secret is used by TOTP and JWT token generators.
     */
    fn secret(&self) -> &[u8] {
        self.totp.secret().as_bytes()
    }

    /**
     * write the TOTP url as a qrcode in the provided `writer`
     */
    pub async fn qrcode<W: AsyncWrite + std::marker::Unpin>(&self, mut writer: W) -> Result<()> {
        let code = QrCode::new(self.totp.to_url()?).map_err(|err| anyhow!(err))?;
        let image = code
            .render::<unicode::Dense1x2>()
            .dark_color(unicode::Dense1x2::Light)
            .light_color(unicode::Dense1x2::Dark)
            .build();

        fn format_colored(text: &str, width: usize) -> String {
            let colored = text.black().on_white().bold();
            format!(
                "{:^width$}\n",
                colored,
                width = width + 8 /* quiet zone */ + colored.len() - colored.input.len()
            )
        }
        writer
            .write_all(format_colored("PPM-WEB TOTP", code.width()).as_bytes())
            .await?;
        writer
            .write_all(format_colored("SCAN ME !", code.width()).as_bytes())
            .await?;
        writer.write_all(image.as_bytes()).await?;
        writer.write_all(b"\n").await?;
        Ok(())
    }
}

impl Authenticator {
    pub fn auth(self: &Arc<Self>) -> AuthRoute {
        AuthRoute(Arc::clone(self))
    }

    pub fn accept(self: &Arc<Self>) -> TokenRoute {
        TokenRoute(Arc::clone(self))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    use salvo::{Response, Router, Service, handler, http::StatusCode, test::TestClient};
    use serde::Serialize;

    #[handler]
    fn test_route(res: &mut Response) {
        res.render("got it");
    }

    #[derive(Serialize)]
    struct TokenForm {
        token: String,
    }

    impl TokenForm {
        pub fn new<T: AsRef<str>>(value: T) -> Self {
            Self {
                token: value.as_ref().to_string(),
            }
        }
    }

    #[tokio::test]
    async fn auth() -> Result<()> {
        let authenticator = Authenticator::new("1234123412341234").await?;
        let service = Service::new(
            Router::new()
                .push(Router::with_path("/token").post(authenticator.accept()))
                .push(Router::new().hoop(authenticator.auth()).get(test_route)),
        );

        let token = authenticator.totp.generate_current();
        let reply = TestClient::post("http://localhost/token")
            .form(&TokenForm::new(token.to_string()))
            .send(&service)
            .await;
        let jwt_token = reply
            .cookies
            .get("jwt_token")
            .with_context(|| format!("no jwt_token in {reply:?}"))?;

        let reply = TestClient::get("http://localhost/").send(&service).await;
        assert_eq!(
            reply.status_code,
            Some(StatusCode::UNAUTHORIZED),
            "invalid reply code: {reply:#?}"
        );

        let reply = TestClient::get("http://localhost/")
            .add_header("cookie", format!("jwt_token={}", jwt_token.value()), true)
            .send(&service)
            .await;
        assert_eq!(
            reply.status_code,
            Some(StatusCode::OK),
            "invalid reply code: {reply:#?}"
        );

        Ok(())
    }

    #[tokio::test]
    async fn burn_totp_token() -> Result<()> {
        let authenticator = Authenticator::new("1234123412341234")
            .await?
            .with_rate_limit(Duration::from_millis(100));
        let service = Service::new(
            Router::new()
                .push(Router::with_path("/token").post(authenticator.accept()))
                .push(Router::new().hoop(authenticator.auth()).get(test_route)),
        );

        let token = authenticator.totp.generate_current();
        let reply = TestClient::post("http://localhost/token")
            .form(&TokenForm::new(token.to_string()))
            .send(&service)
            .await;
        reply
            .cookies
            .get("jwt_token")
            .with_context(|| format!("no jwt_token in {reply:?}"))?;

        let reply = TestClient::post("http://localhost/token")
            .form(&TokenForm::new(token.to_string()))
            .send(&service)
            .await;
        /* token has already been used */
        assert_eq!(
            reply.status_code,
            Some(StatusCode::FORBIDDEN),
            "invalid reply code: {reply:#?}"
        );

        Ok(())
    }

    #[tokio::test]
    async fn jwt_validation() -> Result<()> {
        let authenticator = Authenticator::new("1234123412341234").await?;
        let service = Service::new(
            Router::new().push(Router::new().hoop(authenticator.auth()).get(test_route)),
        );

        let send_request = async |claims: JwtClaims, status: StatusCode| -> Result<()> {
            let jwt_token = jsonwebtoken::encode(
                &jsonwebtoken::Header::default(),
                &claims,
                &authenticator.encoder,
            )?;
            let reply = TestClient::get("http://localhost/")
                .add_header("cookie", format!("jwt_token={}", jwt_token), true)
                .send(&service)
                .await;
            assert_eq!(
                reply.status_code,
                Some(status),
                "invalid reply code: {reply:#?}"
            );
            Ok(())
        };
        send_request(JwtClaims::new(&Duration::from_secs(5)), StatusCode::OK).await?;

        let mut claims = JwtClaims::new(&Duration::from_secs(0));
        claims.exp -= 120;
        send_request(claims, StatusCode::UNAUTHORIZED).await?;

        Ok(())
    }
}
