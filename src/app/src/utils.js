// SPDX-License-Identifier: Zlib
// SPDX-FileCopyrightText: 2026 Sylvain Fargier
// SPDX-FileContributor: Author: Sylvain Fargier <fargier.sylvain@gmail.com>

import { DateTime, Duration, Interval } from "luxon";

/**
 *
 * @param {String} path
 * @param {Boolean} is_ws
 * @returns {String}
 */
export function make_url(path, is_ws) {
  let url;
  if (typeof __API_HOST__ === "undefined") {
    url = new URL(
      `${typeof __BASE_PATH__ !== "undefined" ? __BASE_PATH__ : ""}/${path}`,
      window.location.origin,
    );
  } else {
    url = new URL(`${window.location.protocol}${__API_HOST__}/${path}`);
  }
  if (is_ws) {
    url.protocol = url.protocol.replace("http", "ws");
  }
  return url.href;
}

export function isNil(value) {
  return value === null || typeof value === "undefined";
}

/**
 * @param {?DateTime} date
 */
export function formatDate(date) {
  return date?.toLocaleString(DateTime.DATETIME_SHORT_WITH_SECONDS);
}

export function formatDuration(duration) {
  let millis = duration?.toMillis();
  if (millis >= 5000) {
    return Duration.fromMillis(millis - (millis % 1000))
      .rescale()
      .toHuman({ showZeros: false, unitDisplay: "narrow" })
      .replaceAll(",", "");
  } else if (millis) {
    return duration
      .shiftTo("seconds", "milliseconds")
      .removeZeros()
      .toHuman({ showZeros: false, unitDisplay: "narrow" })
      .replaceAll(",", "");
  }
}

export function formatBytes(value) {
  if (value >= 0x4000_0000) {
    return `${(value / 0x4000_0000).toFixed(2)} GiB`;
  } else if (value >= 0x10_0000) {
    return `${(value / 0x10_0000).toFixed(2)} MiB`;
  } else if (value >= 0x400) {
    return `${(value / 0x400).toFixed(2)} KiB`;
  } else if (value >= 0) {
    return `${value.toFixed(2)} B`;
  }
}

/**
 *
 * @param {DateTime} start_time
 * @param {DateTime} end_time
 * @returns String | null
 */
export function upTime(start_time, end_time) {
  let duration =
    start_time && end_time
      ? Interval.fromDateTimes(start_time, end_time)
      : null;
  return formatDuration(duration?.toDuration());
}

export function mapStatusBadge(status) {
  return (
    {
      running: "success",
      crashed: "failure",
    }[status?.toLowerCase()] ?? ""
  );
}
