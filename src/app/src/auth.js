// SPDX-License-Identifier: Zlib
// SPDX-FileCopyrightText: 2026 Sylvain Fargier
// SPDX-FileContributor: Author: Sylvain Fargier <fargier.sylvain@gmail.com>

import debug from "debug";
import { addError } from "./store";
import { make_url } from "./utils";
import { router } from "./routes";
import { ref } from "vue";

var log = debug("auth");

export const token_url = make_url("token", false);

export async function check_auth() {
  await fetch(token_url, {
    method: "GET",
    credentials: "include",
  }).then(
    (res) => {
      if (res.ok) {
        log("auth ok");
        authenticated.value = true;
      } else if (res.status === 401) {
        log("auth requested");
        authenticated.value = false;
        router.push({ name: "auth" });
      } else {
        authenticated.value = false;
        addError("failed to connect server");
      }
    },
    (err) => {
      authenticated.value = false;
      addError(err?.message ?? "failed to connect server")
    },
  );
}

/**
 * Send an authentication request
 * @param {String} token authentication token
 * @return true on success
 */
export async function authenticate(token) {
  let res = await fetch(token_url, {
    method: "POST",
    credentials: "include",
    body: new URLSearchParams({ token }),
    headers: {
      "Content-type": "application/x-www-form-urlencoded",
    },
  });

  if (res.status === 403) {
    addError("invalid authentication token");
  } else if (!res.ok) {
    addError(`authentication failed: ${res.statusText}`);
  }
  authenticated.value = res.ok;
  return res.ok;
}

/* let's suppose everything is OK (cookie present) */
export const authenticated = ref(true);
