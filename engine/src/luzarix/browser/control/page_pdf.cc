// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/page_pdf.h"

#include <cstdint>
#include <optional>
#include <string>
#include <utility>
#include <variant>
#include <vector>

#include "base/containers/to_vector.h"
#include "base/files/file_path.h"
#include "base/functional/bind.h"
#include "base/memory/ref_counted_memory.h"
#include "base/numerics/safe_conversions.h"
#include "base/task/thread_pool.h"
#include "chrome/browser/printing/print_view_manager.h"
#include "components/printing/browser/print_to_pdf/pdf_print_result.h"
#include "components/printing/browser/print_to_pdf/pdf_print_utils.h"
#include "components/printing/common/print.mojom.h"
#include "content/public/browser/render_frame_host.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/control/result_delivery.h"

namespace luzarix::control {

namespace {

Delivered DeliverPdf(scoped_refptr<base::RefCountedMemory> data,
                     const base::FilePath& file) {
  const std::vector<uint8_t> bytes = base::ToVector(*data);
  Delivered out = Deliver(file, bytes);
  out.fields.Set("size_bytes", base::saturated_cast<int>(bytes.size()));
  return out;
}

void OnDelivered(RpcReplyCallback reply,
                 RpcErrorCallback fail,
                 Delivered result) {
  if (result.problem) {
    std::move(fail).Run("resource", *result.problem);
    return;
  }
  std::move(reply).Run(std::move(result.fields));
}

void OnPrinted(base::FilePath file,
               RpcReplyCallback reply,
               RpcErrorCallback fail,
               print_to_pdf::PdfPrintResult result,
               scoped_refptr<base::RefCountedMemory> data) {
  if (result != print_to_pdf::PdfPrintResult::kPrintSuccess || !data) {
    std::move(fail).Run("internal_error",
                        print_to_pdf::PdfPrintResultToString(result));
    return;
  }
  base::ThreadPool::PostTaskAndReplyWithResult(
      FROM_HERE, {base::MayBlock(), base::TaskPriority::USER_VISIBLE},
      base::BindOnce(&DeliverPdf, std::move(data), std::move(file)),
      base::BindOnce(&OnDelivered, std::move(reply), std::move(fail)));
}

}  // namespace

void PrintPage(PageCall call) {
  content::RenderFrameHost* frame = call.page->GetPrimaryMainFrame();
  std::variant<printing::mojom::PrintPagesParamsPtr, std::string> settings =
      print_to_pdf::GetPrintPagesParams(
          frame->GetLastCommittedURL(), call.params->FindBool("landscape"),
          /*display_header_footer=*/false,
          call.params->FindBool("print_background"),
          call.params->FindDouble("scale"),
          call.params->FindDouble("paper_width_in"),
          call.params->FindDouble("paper_height_in"),
          /*margin_top=*/std::nullopt, /*margin_bottom=*/std::nullopt,
          /*margin_left=*/std::nullopt, /*margin_right=*/std::nullopt,
          /*header_template=*/std::nullopt, /*footer_template=*/std::nullopt,
          /*prefer_css_page_size=*/false, /*generate_tagged_pdf=*/std::nullopt,
          /*generate_document_outline=*/std::nullopt);
  if (std::string* problem = std::get_if<std::string>(&settings)) {
    std::move(call.fail).Run("invalid_params", *problem);
    return;
  }
  auto* printer = printing::PrintViewManager::FromWebContents(call.page);
  if (!printer) {
    std::move(call.fail).Run("invalid_state", "the page cannot be printed");
    return;
  }
  printer->PrintToPdf(
      frame, /*page_ranges=*/std::string(),
      std::move(std::get<printing::mojom::PrintPagesParamsPtr>(settings)),
      base::BindOnce(&OnPrinted, DeliveryFile(*call.params),
                     std::move(call.reply), std::move(call.fail)));
}

}  // namespace luzarix::control
