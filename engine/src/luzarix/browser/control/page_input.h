// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_PAGE_INPUT_H_
#define LUZARIX_BROWSER_CONTROL_PAGE_INPUT_H_

#include <string_view>
#include <vector>

#include "base/functional/callback.h"
#include "base/memory/weak_ptr.h"
#include "base/time/time.h"
#include "base/timer/timer.h"
#include "base/values.h"
#include "content/public/browser/weak_document_ptr.h"
#include "content/public/browser/web_contents_user_data.h"

namespace luzarix::control {

// The input of the API for one page, in the order it came. Chrome drops a
// press, a key and a wheel as long as a page has drawn nothing yet - a person
// would not see what they press - and tells nobody of it. Here they wait until
// the first drawing is on the screen, and what comes after them waits behind
// them. The same with a page whose window was covered or minimised a moment
// ago.
class PageInput : public content::WebContentsUserData<PageInput> {
 public:
  // |ready|: whether the page takes input; false when it drew nothing for too
  // long or was closed.
  using Play = base::OnceCallback<void(bool ready)>;

  PageInput(const PageInput&) = delete;
  PageInput& operator=(const PageInput&) = delete;
  ~PageInput() override;

  static PageInput& Of(content::WebContents& page);

  // A program is about to act on the page. A page nobody could see until now is
  // looked at before it is pressed.
  void Attend();

  // Runs |play| at once or in its turn. |pressing|: the input is of the kind
  // Chrome would drop (Presses()).
  void Take(bool pressing, Play play);

 private:
  friend class content::WebContentsUserData<PageInput>;

  explicit PageInput(content::WebContents* page);

  // Whether nothing speaks against a press now.
  bool IsReady();
  void Look();
  void OnDrawn(bool drawn);
  void Release(bool ready);

  std::vector<Play> waiting_;
  // Until then nobody who brought the page back presses.
  base::TimeTicks looked_at_;
  base::OneShotTimer limit_;
  base::RepeatingTimer looks_;
  // The document that tells when it has drawn.
  content::WeakDocumentPtr asked_;
  base::WeakPtrFactory<PageInput> weak_factory_{this};

  WEB_CONTENTS_USER_DATA_KEY_DECL();
};

// Whether an event of lba/1 presses, types or scrolls. Moves and releases
// reach a page that has not drawn as well, or are of no use to it.
bool Presses(std::string_view kind, const base::DictValue& event);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_PAGE_INPUT_H_
