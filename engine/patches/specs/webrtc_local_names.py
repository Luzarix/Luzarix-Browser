"""The anchored edits of `30-network/webrtc-local-names.patch`: ungoogled-chromium builds without multicast DNS, and
Chromium then has no `.local` names for WebRTC's host candidates at all. The way of a name from the page to the network
service is kept here without that build flag; the names come from `luzarix::network::CreateLocalNameResponder()`."""

PATCH = "luzarix/30-network/webrtc-local-names.patch"

GUARD = "#if BUILDFLAG(ENABLE_MDNS)\n"
GUARD_END = "#endif  // BUILDFLAG(ENABLE_MDNS)\n"
CREATE = "void RenderFrameHostImpl::CreateMdnsResponder(\n"
DECLARE = ("  void CreateMdnsResponder(\n"
           "      mojo::PendingReceiver<network::mojom::MdnsResponder> receiver);\n")
BIND = ("  map->Add<network::mojom::MdnsResponder>(\n"
        "      &BindRenderFrameHostImpl<&RenderFrameHostImpl::CreateMdnsResponder>);\n")
NO_OP = '#include "content/browser/renderer_host/no_op_mdns_responder.h"\n'
CALL = ("  GetStoragePartition()->GetNetworkContext()->CreateMdnsResponder(\n"
        "      std::move(receiver));\n}\n")
ADAPTER = ("  if (base::FeatureList::IsEnabled(\n"
           "          blink::features::kWebRtcHideLocalIpsWithMdns)) {\n")
ADAPTER_MADE = "        std::make_unique<MdnsResponderAdapter>(*GetSupplementable());\n  }\n"

EDITS = {
    "content/browser/BUILD.gn": [
        ('  if (enable_mdns) {\n    sources += [\n      "renderer_host/no_op_mdns_responder.cc",\n',
         '  # Luzarix: names of local addresses do not need multicast DNS.\n'
         '  if (true) {\n    sources += [\n      "renderer_host/no_op_mdns_responder.cc",\n'),
    ],
    "content/browser/browser_interface_binders.cc": [(GUARD + BIND + GUARD_END, BIND)],
    "content/browser/renderer_host/render_frame_host_impl.h": [(GUARD + DECLARE + GUARD_END, DECLARE)],
    "content/browser/renderer_host/render_frame_host_impl.cc": [
        (GUARD + NO_OP + "#endif\n", NO_OP),
        (GUARD + CREATE, CREATE),
        (CALL + GUARD_END, CALL),
    ],
    "third_party/blink/renderer/modules/peerconnection/peer_connection_dependency_factory.cc": [
        (GUARD + ADAPTER, ADAPTER),
        (ADAPTER_MADE + GUARD_END, ADAPTER_MADE),
    ],
}
