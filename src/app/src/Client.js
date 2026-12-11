// SPDX-License-Identifier: Zlib
// SPDX-FileCopyrightText: 2026 Sylvain Fargier
// SPDX-FileContributor: Author: Sylvain Fargier <fargier.sylvain@gmail.com>

import { useWebSocket } from "@vueuse/core";
import { DateTime, Duration } from "luxon";
import debug from "debug";

import { servicesInfo, serviceNameMap, servicesStats, addError } from "./store";
import { isNil, make_url } from "./utils";
import { check_auth } from "./auth";

export const api_url = make_url("ws", true);

var log = debug("client");

export class Client {
  ws;
  status;
  /** @type {null|async (data: any)=>any} */
  onMessage = null;

  constructor(api_url) {
    log("client created");
    this.auth_check = check_auth().finally(() => (this.auth_check = null));
    const { status, send, close, open, ws } = useWebSocket(api_url, {
      autoReconnect: { delay: 1000 },
      autoClose: false,
      onError: async (_ws, err) => {
        log("websocket error");
        if (this.status?.value === "CONNECTING") {
          if (this.auth_check === null) {
            this.auth_check = check_auth().finally(
              () => (this.auth_check = null),
            );
          }
        } else {
          addError(err?.message ?? "server connection closed");
        }
      },
      onMessage: async (ws, event) => {
        try {
          let data = JSON.parse(await event.data.text());
          log("message received", data);

          let update_list = false;
          if (data.hasOwnProperty("error")) {
            addError(data.error);
          } else if (data?.id === "list") {
            serviceNameMap.value = data.result;
          } else if (data?.id === "info") {
            for (const [id, info] of Object.entries(data.result)) {
              if (!serviceNameMap.value?.hasOwnProperty(id)) {
                update_list = true;
              }

              if (servicesInfo.value === null) {
                servicesInfo.value = {};
              }
              servicesInfo.value[id] = this.prepare_info(info);
            }
          } else if (data?.id === "stats") {
            for (const [id, stats] of Object.entries(data.result)) {
              if (!serviceNameMap.value?.hasOwnProperty(id)) {
                update_list = true;
              }

              if (servicesStats.value === null) {
                servicesStats.value = {};
              }
              servicesStats.value[id] = this.prepare_stats(stats);
            }
          }
          if (update_list) {
            send('{"id":"list","method":"list"}');
          }
          await this.onMessage?.(data);
        } catch (e) {
          log("error", e);
        }
      },
    });
    this.ws = { ws, close, send, open };
    this.status = status;
    this.onMessage = null;
  }

  prepare_info(info) {
    if (info) {
      if (info.start_time) {
        info.start_time = DateTime.fromISO(info.start_time);
      }
      if (info.end_time) {
        info.end_time = DateTime.fromISO(info.end_time);
      }
    }
    return info;
  }

  prepare_stats(stats) {
    if (stats) {
      if (!isNil(stats.uptime)) {
        stats.uptime = Duration.fromMillis(stats.uptime / 1e3);
      }
      if (!isNil(stats.cpu_time)) {
        stats.cpu_time = Duration.fromMillis(stats.cpu_time / 1e3);
      }
    }
    return stats;
  }

  /**
   *
   * @param {string|object} request
   */
  send(request) {
    let data = typeof request === "string" ? request : JSON.stringify(request);
    log("sending", data);
    this.ws?.send?.(data);
  }

  close() {
    log("closing client");
    this.ws?.close?.();
  }

  /**
   *
   * @param {null|string} service
   */
  request_info(service) {
    this.send({ id: "info", method: "info", params: { service } });
  }

  /**
   *
   * @param {null|string} service
   */
  request_stats(service) {
    this.send({ id: "stats", method: "stats", params: { service } });
  }

  request_list() {
    this.send('{"id":"list","method":"list"}');
  }

  request_clock_check() {
    this.send('{"id":"clock-check","method":"clock-check"}');
  }
}

export const client = new Client(api_url);
