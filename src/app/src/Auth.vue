<script setup>
// SPDX-License-Identifier: Zlib
// SPDX-FileCopyrightText: 2026 Sylvain Fargier
// SPDX-FileContributor: Author: Sylvain Fargier <fargier.sylvain@gmail.com>
//
import { Button, Card } from "./components";
import { ref } from "vue";
import { authenticate } from "./auth";
import { router } from "./routes";
import { client } from "./Client";

const code = ref("");

async function submit() {
    if (await authenticate(code.value)) {
        router.push({ name: "list" });
        client.ws.open();
    }
}
</script>
<template>
    <div class="col-span-12 flex h-100 justify-center">
        <Card class="h-fit my-auto">
            <template #header>
                <h3 class="mx-auto">One Time Password</h3>
            </template>
            <div class="w-full h-fit p-1 grid gric-cols-1 justify-items-end gap-1 relative" @keydown.enter="submit">
                <input
                    class="md:py-1.5 text-center shadow-sm rounded flex-12"
                    type="text"
                    id="code"
                    name="code"
                    autocomplete="one-time-code"
                    inputmode="numeric"
                    pattern="[0-9]*"
                    autofocus
                    required
                    dir="auto"
                    v-model="code"
                />
                <Button
                    @click="submit"
                    class="text-xs md:absolute h-fit md:my-auto md:top-0 md:bottom-0 md:left-2 md:shadow!"
                    >send</Button
                >
            </div>
        </Card>
    </div>
</template>
