// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/connection_memory.h"

#include <cstdint>
#include <map>
#include <optional>
#include <string>
#include <string_view>
#include <utility>

#include "base/files/file_path.h"
#include "base/files/file_util.h"
#include "base/json/json_reader.h"
#include "base/json/json_writer.h"
#include "base/strings/strcat.h"
#include "base/strings/string_number_conversions.h"
#include "base/time/time.h"
#include "chrome/common/chrome_constants.h"
#include "luzarix/browser/control/digest_hash.h"

namespace luzarix::control {

namespace {

// Expiry by {kind, id}: sorted, and one entry per connection.
using Memory = std::map<std::pair<std::string, std::string>, base::Time>;

base::DictValue ReadJson(const base::FilePath& path) {
  std::string text;
  if (!base::ReadFileToString(path, &text)) {
    return {};
  }
  return base::JSONReader::ReadDict(text, base::JSON_PARSE_CHROMIUM_EXTENSIONS)
      .value_or(base::DictValue());
}

// `TransportSecurity` (net/http/transport_security_persister.cc); the host is
// a hash already.
void AddStrictTransport(const base::DictValue& file, Memory& memory) {
  const base::ListValue* entries = file.FindList("sts");
  if (!entries) {
    return;
  }
  for (const base::Value& entry : *entries) {
    const base::DictValue* fields = entry.GetIfDict();
    const std::string* host = fields ? fields->FindString("host") : nullptr;
    const std::optional<double> expiry =
        fields ? fields->FindDouble("expiry") : std::nullopt;
    if (!host || !expiry) {
      continue;
    }
    const bool subdomains =
        fields->FindBool("sts_include_subdomains").value_or(false);
    memory[{"strict_transport",
            Sha256OfString(base::StrCat(
                {*host, "\n", subdomains ? "subdomains" : "host"}))}] =
        base::Time::FromSecondsSinceUnixEpoch(*expiry);
  }
}

// `net.http_server_properties` of `Network Persistent State`
// (net/http/http_server_properties_manager.cc).
void AddAlternatives(const base::DictValue& file, Memory& memory) {
  const base::ListValue* servers =
      file.FindListByDottedPath("net.http_server_properties.servers");
  if (!servers) {
    return;
  }
  for (const base::Value& entry : *servers) {
    const base::DictValue* fields = entry.GetIfDict();
    const std::string* server = fields ? fields->FindString("server") : nullptr;
    const base::ListValue* services =
        fields ? fields->FindList("alternative_service") : nullptr;
    if (!server || !services) {
      continue;
    }
    const base::Value* partition = fields->Find("anonymization");
    for (const base::Value& service : *services) {
      const base::DictValue* s = service.GetIfDict();
      const std::string* expiration =
          s ? s->FindString("expiration") : nullptr;
      const std::string* protocol =
          s ? s->FindString("protocol_str") : nullptr;
      int64_t expires = 0;
      if (!protocol || !expiration ||
          !base::StringToInt64(*expiration, &expires)) {
        continue;
      }
      const std::string* host = s->FindString("host");
      memory[{"alternative_service",
              Sha256OfString(base::StrCat(
                  {*server, "\n",
                   partition ? base::WriteJson(*partition).value_or("") : "",
                   "\n", *protocol, "\n", host ? *host : std::string(), "\n",
                   base::NumberToString(s->FindInt("port").value_or(0))}))}] =
          base::Time::FromDeltaSinceWindowsEpoch(base::Microseconds(expires));
    }
  }
}

}  // namespace

base::ListValue ConnectionMemoryOf(const base::FilePath& network_folder) {
  Memory memory;
  AddStrictTransport(
      ReadJson(
          network_folder.Append(chrome::kTransportSecurityPersisterFilename)),
      memory);
  AddAlternatives(
      ReadJson(network_folder.Append(chrome::kNetworkPersistentStateFilename)),
      memory);
  base::ListValue out;
  for (const auto& [key, expiry] : memory) {
    const int64_t minute = expiry.ToTimeT() / 60 * 60;
    out.Append(base::DictValue()
                   .Set("kind", key.first)
                   .Set("id", key.second)
                   .Set("expires_minute", static_cast<double>(minute)));
  }
  return out;
}

}  // namespace luzarix::control
