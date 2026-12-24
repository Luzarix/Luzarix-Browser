"""The anchored edits of `30-network/worker-requests.patch`: `network.log.subscribe` hears of the requests of workers.
Blink keeps a record of every load (`ResourceLoadInfo`) and hands it to the browser through the frame it belongs to; the
records of shared and service workers go nowhere. While the log is on, the wrapper that finishes a worker's record gives
it to `luzarix::worker_requests`, which names the worker in it or reports it. No request is intercepted, none waits."""

PATCH = "luzarix/30-network/worker-requests.patch"

WRAPPER = "third_party/blink/{}/resource_load_info_notifier_wrapper"
CREATE = ("WorkerFetchContext::CreateResourceLoadInfoNotifierWrapper() {\n"
          "  return web_context_->CreateResourceLoadInfoNotifierWrapper();\n}\n")
COUNTED = "  resource_load_info_->raw_body_bytes = status.encoded_body_length;\n"

EDITS = {
    "third_party/blink/public/mojom/loader/resource_load_info.mojom": [
        ("  bool did_use_server_http_auth;\n};\n",
         "  bool did_use_server_http_auth;\n\n"
         "  // Luzarix: the script of the page's dedicated worker that made the request,\n"
         "  // while the browser logs requests (`network.log.subscribe`).\n"
         "  url.mojom.Url? luzarix_worker;\n};\n"),
    ],
    WRAPPER.format("public/platform") + ".h": [
        ('#include "base/byte_size.h"\n', '#include "base/byte_size.h"\n#include "base/functional/callback.h"\n'),
        ("  void NotifyResourceLoadCanceled(int net_error);\n",
         "  void NotifyResourceLoadCanceled(int net_error);\n\n"
         "  // Luzarix: |observer| gets the finished record on the thread of the load,\n"
         "  // and whether a frame is told of it afterwards.\n"
         "  void SetLuzarixObserver(\n"
         "      base::OnceCallback<void(bool, mojom::ResourceLoadInfo&)> observer) {\n"
         "    luzarix_observer_ = std::move(observer);\n  }\n"),
        ("  bool is_ad_resource_ = false;\n",
         "  bool is_ad_resource_ = false;\n\n"
         "  base::OnceCallback<void(bool, mojom::ResourceLoadInfo&)> luzarix_observer_;\n"),
    ],
    WRAPPER.format("renderer/platform/exported") + ".cc": [
        (COUNTED,
         COUNTED + "\n  // Luzarix: the requests of workers for `network.log.subscribe`.\n"
         "  if (luzarix_observer_) {\n"
         "    std::move(luzarix_observer_)\n"
         "        .Run(weak_wrapper_resource_load_info_notifier_.MaybeValid(),\n"
         "             *resource_load_info_);\n  }\n"),
    ],
    "third_party/blink/renderer/core/loader/worker_fetch_context.cc": [
        ('#include "base/feature_list.h"\n',
         '#include "luzarix/renderer/worker_requests/worker_requests.h"  // Luzarix\n\n#include "base/feature_list.h"\n'),
        (CREATE,
         "WorkerFetchContext::CreateResourceLoadInfoNotifierWrapper() {\n"
         "  auto wrapper = web_context_->CreateResourceLoadInfoNotifierWrapper();\n"
         "  // Luzarix: the requests of workers for `network.log.subscribe`.\n"
         "  auto* worker = DynamicTo<WorkerGlobalScope>(global_scope_.Get());\n"
         "  if (worker && luzarix::worker_requests::AreLogged()) {\n"
         "    using Kind = luzarix::mojom::WorkerKind;\n"
         "    const Kind kind = worker->IsServiceWorkerGlobalScope() ? Kind::kService\n"
         "                      : worker->IsSharedWorkerGlobalScope() ? Kind::kShared\n"
         "                                                           : Kind::kDedicated;\n"
         "    wrapper->SetLuzarixObserver(luzarix::worker_requests::ObserverOf(\n"
         "        kind, worker->IsUrlValid() ? GURL(worker->Url()) : GURL()));\n"
         "  }\n"
         "  return wrapper;\n}\n"),
    ],
    "third_party/blink/renderer/core/loader/DEPS": [
        ('  "+base/strings/utf_string_conversions.h",\n',
         '  "+base/strings/utf_string_conversions.h",\n  "+luzarix/renderer/worker_requests",\n'),
    ],
    "third_party/blink/renderer/core/BUILD.gn": [
        ('    "//ui/gfx/geometry:geometry_skia",\n    "//ui/strings",\n  ]\n\n  if (is_mac) {\n    deps += [ "//ui/base/mojom" ]\n',
         '    "//ui/gfx/geometry:geometry_skia",\n    "//ui/strings",\n    "//luzarix/renderer/worker_requests",\n  ]\n\n'
         '  if (is_mac) {\n    deps += [ "//ui/base/mojom" ]\n'),
    ],
}
