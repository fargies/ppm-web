// SPDX-License-Identifier: Zlib
// SPDX-FileCopyrightText: 2026 Sylvain Fargier
// SPDX-FileContributor: Author: Sylvain Fargier <fargier.sylvain@gmail.com>

import { createApp } from "vue";
import "./style.css";
import App from "./App.vue";
import { router } from "./routes";
import { check_auth } from "./auth";

createApp(App).use(router).mount("#app");

check_auth()
