// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/fonts/model_font_data.h"

#include <map>
#include <memory>
#include <optional>
#include <string>
#include <utility>
#include <vector>

#include "base/feature_list.h"
#include "base/functional/bind.h"
#include "base/memory/raw_ref.h"
#include "base/no_destructor.h"
#include "base/task/sequenced_task_runner.h"
#include "base/task/thread_pool.h"
#include "components/services/font_data/font_data_service_impl.h"
#include "luzarix/browser/hooks/fonts/font_filter.h"
#include "luzarix/browser/hooks/fonts/process_fonts.h"
#include "mojo/public/cpp/bindings/receiver_set.h"
#include "skia/ext/font_utils.h"
#include "third_party/skia/include/core/SkFontMgr.h"
#include "third_party/skia/include/core/SkFontStyle.h"
#include "third_party/skia/include/core/SkTypeface.h"

namespace luzarix::hooks {

namespace {

namespace mojom = font_data_service::mojom;

SkFontStyle ToSkia(const mojom::TypefaceStyle& style) {
  SkFontStyle::Slant slant = SkFontStyle::kUpright_Slant;
  if (style.slant == mojom::TypefaceSlant::kItalic) {
    slant = SkFontStyle::kItalic_Slant;
  } else if (style.slant == mojom::TypefaceSlant::kOblique) {
    slant = SkFontStyle::kOblique_Slant;
  }
  return SkFontStyle(style.weight, style.width, slant);
}

// What Chrome answers for a family the host has in no style.
mojom::MatchFamilyNameFailure NoSuchFamily() {
  return base::FeatureList::IsEnabled(
             font_data_service::kCacheUnmatchedFontFamilies)
             ? mojom::MatchFamilyNameFailure::kNoSuchFamily
             : mojom::MatchFamilyNameFailure::kNoMatch;
}

// Chrome's service, asked only for the fonts of the model's device: a hidden
// family is answered as a family the host does not have, a hidden fallback
// as no font for the character, so Blink goes on to the next installed font.
class ModelFontDataService : public mojom::FontDataService {
 public:
  explicit ModelFontDataService(const FontFilter& filter) : filter_(filter) {}

  void Bind(mojo::PendingReceiver<mojom::FontDataService> receiver) {
    receivers_.Add(this, std::move(receiver));
  }

  void MatchFamilyName(const std::string& family_name,
                       mojom::TypefaceStylePtr style,
                       MatchFamilyNameCallback callback) override {
    if (!filter_->AllowsFamily(family_name)) {
      std::move(callback).Run(
          mojom::MatchFamilyNameResponse::NewFailure(NoSuchFamily()));
      return;
    }
    chrome_.MatchFamilyName(family_name, std::move(style), std::move(callback));
  }

  void MatchFamilyNameCharacter(
      const std::string& family_name,
      mojom::TypefaceStylePtr style,
      const std::vector<std::string>& bcp47s,
      int32_t character,
      MatchFamilyNameCharacterCallback callback) override {
    std::vector<const char*> tags;
    for (const std::string& tag : bcp47s) {
      tags.push_back(tag.c_str());
    }
    const sk_sp<SkTypeface> typeface =
        skia::DefaultFontMgr()->matchFamilyStyleCharacter(
            family_name.c_str(), ToSkia(*style), tags.data(),
            static_cast<int>(tags.size()), character);
    if (typeface && !filter_->AllowsTypeface(*typeface)) {
      std::move(callback).Run(nullptr);
      return;
    }
    chrome_.MatchFamilyNameCharacter(family_name, std::move(style), bcp47s,
                                     character, std::move(callback));
  }

  void GetAllFamilyNames(GetAllFamilyNamesCallback callback) override {
    chrome_.GetAllFamilyNames(base::BindOnce(
        [](const FontFilter* filter, GetAllFamilyNamesCallback reply,
           const std::vector<std::string>& names) {
          std::vector<std::string> kept;
          for (const std::string& name : names) {
            if (filter->AllowsFamily(name)) {
              kept.push_back(name);
            }
          }
          std::move(reply).Run(kept);
        },
        base::Unretained(&*filter_), std::move(callback)));
  }

  void LegacyMakeTypeface(const std::optional<std::string>& family_name,
                          mojom::TypefaceStylePtr style,
                          LegacyMakeTypefaceCallback callback) override {
    // A hidden family gives the default typeface, as an absent one does.
    const bool hidden = family_name && !filter_->AllowsFamily(*family_name);
    chrome_.LegacyMakeTypeface(
        hidden ? std::optional<std::string>() : family_name, std::move(style),
        std::move(callback));
  }

  void MatchLocalFont(const std::string& font_unique_name,
                      MatchLocalFontCallback callback) override {
    if (!filter_->AllowsUniqueFont(font_unique_name)) {
      std::move(callback).Run(nullptr);
      return;
    }
    chrome_.MatchLocalFont(font_unique_name, std::move(callback));
  }

 private:
  const raw_ref<const FontFilter> filter_;
  font_data_service::FontDataServiceImpl chrome_;
  mojo::ReceiverSet<mojom::FontDataService> receivers_;
};

base::SequencedTaskRunner* FontTaskRunner() {
  static base::NoDestructor<scoped_refptr<base::SequencedTaskRunner>> runner(
      base::ThreadPool::CreateSequencedTaskRunner(
          {base::MayBlock(), base::TaskPriority::USER_BLOCKING}));
  return runner->get();
}

// One service per model list, on the font sequence for the host's lifetime.
void BindOnSequence(const FontFilter* filter,
                    mojo::PendingReceiver<mojom::FontDataService> receiver) {
  static base::NoDestructor<
      std::map<const FontFilter*, std::unique_ptr<ModelFontDataService>>>
      services;
  std::unique_ptr<ModelFontDataService>& service = (*services)[filter];
  if (!service) {
    service = std::make_unique<ModelFontDataService>(*filter);
  }
  service->Bind(std::move(receiver));
}

}  // namespace

bool BindModelFontData(
    int process_id,
    mojo::PendingReceiver<mojom::FontDataService>& receiver) {
  const FontFilter* filter = FontFilterOfProcess(process_id);
  if (!filter) {
    return false;
  }
  FontTaskRunner()->PostTask(
      FROM_HERE, base::BindOnce(&BindOnSequence, base::Unretained(filter),
                                std::move(receiver)));
  return true;
}

}  // namespace luzarix::hooks
