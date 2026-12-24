// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_WORKER_REQUESTS_WORKER_REQUESTS_H_
#define LUZARIX_RENDERER_WORKER_REQUESTS_WORKER_REQUESTS_H_

#include "base/functional/callback.h"
#include "luzarix/common/mojom/worker_requests.mojom.h"
#include "mojo/public/cpp/bindings/pending_remote.h"
#include "third_party/blink/public/mojom/loader/resource_load_info.mojom-forward.h"
#include "url/gurl.h"

// The requests of workers for `network.log.subscribe`. Blink makes a record of
// every load it finishes; for a page it goes to the browser, for shared and
// service workers it goes nowhere. While the log is on, the record of a
// worker's load is also given to the function of ObserverOf(). Every function
// may be called on any thread.
namespace luzarix::worker_requests {

using LoadObserver =
    base::OnceCallback<void(bool frame_is_told,
                            blink::mojom::ResourceLoadInfo& load)>;

// Reports to |log| from now on, or to nobody.
void SetLog(mojo::PendingRemote<mojom::WorkerRequestLog> log);

// Whether anybody listens: false costs a request one atomic load.
bool AreLogged();

// What to do with one finished load of the worker running |script| (empty
// while that script itself is loaded): a load a frame is told of gets the
// worker's address, another one goes to the log.
LoadObserver ObserverOf(mojom::WorkerKind kind, GURL script);

}  // namespace luzarix::worker_requests

#endif  // LUZARIX_RENDERER_WORKER_REQUESTS_WORKER_REQUESTS_H_
