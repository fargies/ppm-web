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

use std::{ops::Deref, sync::{Arc, atomic::Ordering}};

use salvo::{
    Depot, FlowCtrl, Handler, Request, Response, async_trait, http::{
        Method, StatusError, cookie::{Cookie, time::OffsetDateTime},
    }, jwt_auth::{JwtAuthDepotExt, JwtAuthState},
};

use super::{Authenticator, JwtClaims};

/** authented route, used as a guard hoop to protect some routes */
pub struct AuthRoute(pub(super) Arc<Authenticator>);

#[async_trait]
impl Handler for AuthRoute {
    #[tracing::instrument(level = "TRACE", parent = None, name = "ppm-web:hoop:auth", skip_all, fields(remote_addr = ?req.remote_addr()))]
    async fn handle(
        &self,
        req: &mut Request,
        depot: &mut Depot,
        res: &mut Response,
        ctrl: &mut FlowCtrl,
    ) {
        self.0.jwt.handle(req, depot, res, ctrl).await;
        if depot.jwt_auth_state() != JwtAuthState::Authorized {
            tracing::error!("authentication failed");
        }
    }
}

/** endpoint to create and refresh JWT token using TOTP codes */
pub struct TokenRoute(pub(super) Arc<Authenticator>);

impl Deref for TokenRoute {
    type Target = Authenticator;

    fn deref(&self) -> &Self::Target {
        self.0.as_ref()
    }
}

impl TokenRoute {
    fn send_jwt(&self, res: &mut Response) {
        let claims = JwtClaims::new(&self.duration);

        match jsonwebtoken::encode(&jsonwebtoken::Header::default(), &claims, &self.encoder) {
            Ok(jwt) => {
                let mut cookie = Cookie::new("jwt_token", jwt);
                if let Ok(exp) = OffsetDateTime::from_unix_timestamp(claims.exp as i64) {
                    cookie.set_expires(exp);
                }
                cookie.set_http_only(true);
                res.add_cookie(cookie).render("ok");
            }
            Err(err) => {
                tracing::error!(?err, "failed to generate jwt");
                res.render(StatusError::internal_server_error());
            }
        };
    }
}

#[async_trait]
impl Handler for TokenRoute {
    #[tracing::instrument(level = "TRACE", parent = None, name = "ppm-web:hoop:token", skip_all, fields(remote_addr = ?req.remote_addr()))]
    async fn handle(
        &self,
        req: &mut Request,
        depot: &mut Depot,
        res: &mut Response,
        ctrl: &mut FlowCtrl,
    ) {
        if req.method() == Method::POST {
            /* rate-limit this request */
            self.limit.acquire().await;

            /* POST request -> retrieve TOTP code and generate JWT token */
            if let Some(slot) = req
                .form::<String>("token")
                .await
                .inspect(|token| tracing::trace!(?token, "token found"))
                .and_then(|token| self.totp.check_current(&token))
                && self.last.fetch_max(slot, Ordering::Relaxed) < slot
            {
                tracing::debug!("user authenticated");
                self.send_jwt(res);
            } else {
                tracing::debug!("authentication failed");
                res.render(StatusError::forbidden());
            }
            ctrl.cease();
        } else {
            /* likely GET request -> refresh JWT token */
            self.jwt.handle(req, depot, res, ctrl).await;
            if depot.jwt_auth_state() == JwtAuthState::Authorized {
                /* renew the token */
                self.send_jwt(res);
            }
        }
    }
}
