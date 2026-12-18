// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 19: navigator.connection as Chrome reports it: the network quality Chrome measures through the gateway,
// rounded and salted per host by Chrome's own code (windows and workers).

(self.LUZARIX_PROBES ||= {}).network_information = async () => {
  const connection = self.navigator.connection;
  if (!connection) {
    return null;
  }
  return {
    effective_type: connection.effectiveType, rtt: connection.rtt, downlink: connection.downlink,
    save_data: connection.saveData, type: connection.type ?? null, downlink_max: connection.downlinkMax ?? null,
  };
};
