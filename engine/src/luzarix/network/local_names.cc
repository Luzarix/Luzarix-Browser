// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/network/local_names.h"

#include <functional>
#include <map>
#include <memory>
#include <string>
#include <utility>

#include "base/no_destructor.h"
#include "base/strings/string_util.h"
#include "base/uuid.h"
#include "luzarix/network/closed_network.h"
#include "mojo/public/cpp/bindings/self_owned_receiver.h"
#include "net/base/network_change_notifier.h"
#include "services/network/public/mojom/mdns_responder.mojom.h"

namespace luzarix::network {

namespace {

using Names = std::map<std::string, net::IPAddress, std::less<>>;
using ConnectionType = net::NetworkChangeNotifier::ConnectionType;

// The home network's size every consumer router uses.
constexpr uint32_t kPrefixLength = 24;

// Every name alive in this process: a name made for one page is resolved for
// any other, as multicast DNS does on one computer.
Names& AllNames() {
  static base::NoDestructor<Names> names;
  return *names;
}

class LocalNameResponder : public ::network::mojom::MdnsResponder {
 public:
  LocalNameResponder() = default;
  LocalNameResponder(const LocalNameResponder&) = delete;
  LocalNameResponder& operator=(const LocalNameResponder&) = delete;
  ~LocalNameResponder() override {
    for (const auto& [address, name] : names_) {
      AllNames().erase(name.text);
    }
  }

  // ::network::mojom::MdnsResponder:
  void CreateNameForAddress(const net::IPAddress& address,
                            CreateNameForAddressCallback callback) override {
    if (!address.IsValid()) {
      std::move(callback).Run(std::string(),
                              /*announcement_scheduled=*/false);
      return;
    }
    Name& name = names_[address];
    if (name.references++ == 0) {
      name.text = base::Uuid::GenerateRandomV4().AsLowercaseString() + ".local";
      AllNames()[name.text] = address;
    }
    std::move(callback).Run(name.text, /*announcement_scheduled=*/true);
  }

  void RemoveNameForAddress(const net::IPAddress& address,
                            RemoveNameForAddressCallback callback) override {
    const auto found = names_.find(address);
    const bool removed =
        found != names_.end() && --found->second.references == 0;
    if (removed) {
      AllNames().erase(found->second.text);
      names_.erase(found);
    }
    std::move(callback).Run(removed, /*goodbye_scheduled=*/removed);
  }

 private:
  struct Name {
    std::string text;
    int references = 0;
  };

  std::map<net::IPAddress, Name> names_;
};

}  // namespace

void CreateLocalNameResponder(
    mojo::PendingReceiver<::network::mojom::MdnsResponder> receiver) {
  mojo::MakeSelfOwnedReceiver(std::make_unique<LocalNameResponder>(),
                              std::move(receiver));
}

std::optional<net::IPAddress> AddressOfLocalName(std::string_view host) {
  if (host.ends_with('.')) {
    host.remove_suffix(1);
  }
  const auto found = AllNames().find(base::ToLowerASCII(host));
  if (found == AllNames().end()) {
    return std::nullopt;
  }
  return found->second;
}

net::NetworkInterfaceList ModelNetworkList(
    const net::NetworkInterfaceList& real) {
  net::NetworkInterface model;
  if (!model.address.AssignFromIPLiteral(ModelLanAddress())) {
    return {};
  }
  model.name = "{" + base::Uuid::GenerateRandomV4().AsLowercaseString() + "}";
  model.friendly_name = "Ethernet";
  model.interface_index = 0;
  model.type = ConnectionType::CONNECTION_ETHERNET;
  model.prefix_length = kPrefixLength;
  model.ip_address_attributes = net::IP_ADDRESS_ATTRIBUTE_NONE;
  for (const net::NetworkInterface& network : real) {
    if (network.type == ConnectionType::CONNECTION_WIFI ||
        network.type == ConnectionType::CONNECTION_ETHERNET) {
      model.name = network.name;
      model.friendly_name = network.friendly_name;
      model.type = network.type;
      break;
    }
  }
  return {model};
}

}  // namespace luzarix::network
