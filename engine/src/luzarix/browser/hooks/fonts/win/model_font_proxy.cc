// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/fonts/win/model_font_proxy.h"

#include <stdint.h>

#include <memory>
#include <string>
#include <utility>

#include "base/files/file.h"
#include "base/functional/bind.h"
#include "base/memory/raw_ref.h"
#include "base/strings/utf_string_conversions.h"
#include "luzarix/browser/hooks/fonts/font_filter.h"
#include "luzarix/browser/hooks/fonts/process_fonts.h"
#include "mojo/public/cpp/bindings/pending_remote.h"
#include "mojo/public/cpp/bindings/remote.h"
#include "mojo/public/cpp/bindings/self_owned_receiver.h"

namespace luzarix::hooks {

namespace {

using blink::mojom::DWriteFontProxy;

// A character mapped to a family the model's device does not have maps to
// no family, as on a device without it.
void HideUninstalled(const FontFilter* filter,
                     DWriteFontProxy::MapCharactersCallback callback,
                     blink::mojom::MapCharactersResultPtr result) {
  if (result && result->family_index != UINT32_MAX &&
      !filter->AllowsFamily(base::UTF16ToUTF8(result->family_name))) {
    result->family_index = UINT32_MAX;
    result->family_name.clear();
  }
  std::move(callback).Run(std::move(result));
}

// Chrome's proxy, asked only for the fonts of the model's device.
class ModelFontProxy : public DWriteFontProxy {
 public:
  ModelFontProxy(const FontFilter& filter,
                 mojo::PendingRemote<DWriteFontProxy> chrome)
      : filter_(filter), chrome_(std::move(chrome)) {}

  void FindFamily(const std::u16string& family_name,
                  FindFamilyCallback callback) override {
    if (!filter_->AllowsFamily(base::UTF16ToUTF8(family_name))) {
      std::move(callback).Run(UINT32_MAX);
      return;
    }
    chrome_->FindFamily(family_name, std::move(callback));
  }

  void GetFamilyCount(GetFamilyCountCallback callback) override {
    chrome_->GetFamilyCount(std::move(callback));
  }

  void GetFamilyNames(uint32_t family_index,
                      GetFamilyNamesCallback callback) override {
    chrome_->GetFamilyNames(family_index, std::move(callback));
  }

  void GetFontFileHandles(uint32_t family_index,
                          GetFontFileHandlesCallback callback) override {
    chrome_->GetFontFileHandles(family_index, std::move(callback));
  }

  void MatchUniqueFont(const std::u16string& font_unique_name,
                       MatchUniqueFontCallback callback) override {
    if (!filter_->AllowsUniqueFont(base::UTF16ToUTF8(font_unique_name))) {
      std::move(callback).Run(base::File(), 0);
      return;
    }
    chrome_->MatchUniqueFont(font_unique_name, std::move(callback));
  }

  void MapCharacters(const std::u16string& text,
                     blink::mojom::DWriteFontStylePtr font_style,
                     const std::u16string& locale_name,
                     uint32_t reading_direction,
                     const std::u16string& base_family_name,
                     MapCharactersCallback callback) override {
    chrome_->MapCharacters(
        text, std::move(font_style), locale_name, reading_direction,
        base_family_name,
        base::BindOnce(&HideUninstalled, base::Unretained(&*filter_),
                       std::move(callback)));
  }

 private:
  const raw_ref<const FontFilter> filter_;
  mojo::Remote<DWriteFontProxy> chrome_;
};

void BindProxy(int process_id,
               const FontProxyBinder& chrome,
               mojo::PendingReceiver<DWriteFontProxy> receiver) {
  const FontFilter* filter = FontFilterOfProcess(process_id);
  if (!filter) {
    chrome.Run(std::move(receiver));
    return;
  }
  mojo::PendingRemote<DWriteFontProxy> remote;
  chrome.Run(remote.InitWithNewPipeAndPassReceiver());
  mojo::MakeSelfOwnedReceiver(
      std::make_unique<ModelFontProxy>(*filter, std::move(remote)),
      std::move(receiver));
}

}  // namespace

FontProxyBinder ModelFontProxyBinder(int process_id, FontProxyBinder chrome) {
  return base::BindRepeating(&BindProxy, process_id, std::move(chrome));
}

}  // namespace luzarix::hooks
