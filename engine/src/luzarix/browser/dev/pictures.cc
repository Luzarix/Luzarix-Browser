// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/dev/pictures.h"

#include <memory>
#include <string>
#include <utility>

#include "base/containers/span.h"
#include "base/files/file_util.h"
#include "base/functional/bind.h"
#include "base/json/json_writer.h"
#include "base/logging.h"
#include "base/memory/ref_counted_memory.h"
#include "base/strings/string_number_conversions.h"
#include "base/task/thread_pool.h"
#include "base/time/time.h"
#include "base/values.h"
#include "components/viz/common/frame_sinks/copy_output_result.h"
#include "content/public/browser/render_widget_host.h"
#include "content/public/browser/render_widget_host_iterator.h"
#include "content/public/browser/render_widget_host_view.h"
#include "ui/aura/env.h"
#include "ui/aura/window.h"
#include "ui/aura/window_tree_host.h"
#include "ui/gfx/geometry/rect.h"
#include "ui/gfx/image/image.h"
#include "ui/snapshot/snapshot_aura.h"

namespace luzarix::dev {

namespace {

void WriteInBackground(base::FilePath path, std::string data) {
  base::ThreadPool::PostTask(
      FROM_HERE, {base::MayBlock(), base::TaskPriority::USER_VISIBLE},
      base::BindOnce(
          [](const base::FilePath& path, const std::string& data) {
            if (!base::WriteFile(path, data)) {
              LOG(ERROR) << "luzarix dev driver: cannot write " << path;
            }
          },
          std::move(path), std::move(data)));
}

void WritePicture(base::FilePath path, gfx::Image image) {
  scoped_refptr<base::RefCountedMemory> png =
      image.IsEmpty() ? nullptr : image.As1xPNGBytes();
  if (!png || !png->size()) {
    LOG(ERROR) << "luzarix dev driver: no picture for " << path;
    return;
  }
  const base::span<const uint8_t> bytes(*png);
  WriteInBackground(std::move(path), std::string(bytes.begin(), bytes.end()));
}

void WriteSurface(base::FilePath path,
                  const content::CopyFromSurfaceResult& result) {
  if (!result.has_value() || result->bitmap.drawsNothing()) {
    LOG(ERROR) << "luzarix dev driver: no surface picture for " << path;
    return;
  }
  WritePicture(std::move(path), gfx::Image::CreateFrom1xBitmap(result->bitmap));
}

base::ListValue RectList(const gfx::Rect& rect) {
  base::ListValue list;
  list.Append(rect.x());
  list.Append(rect.y());
  list.Append(rect.width());
  list.Append(rect.height());
  return list;
}

// Shown windows under |window| that have a name (page views, popups, views
// widgets), with their screen bounds: shows where a popup was drawn.
void DescribeTree(aura::Window* window, base::ListValue& out) {
  for (aura::Window* child : window->children()) {
    if (!child->IsVisible()) {
      continue;
    }
    if (!child->GetName().empty()) {
      base::DictValue entry;
      entry.Set("name", child->GetName());
      entry.Set("bounds", RectList(child->GetBoundsInScreen()));
      out.Append(std::move(entry));
    }
    DescribeTree(child, out);
  }
}

}  // namespace

void TakePictures(const base::FilePath& output, const std::string& name) {
  base::ListValue index;
  int count = 0;
  for (aura::WindowTreeHost* host :
       aura::Env::GetInstance()->window_tree_hosts()) {
    aura::Window* window = host->window();
    if (!window->IsVisible()) {
      continue;
    }
    const std::string file =
        name + "-" + base::NumberToString(count++) + ".png";
    base::DictValue entry;
    entry.Set("file", file);
    entry.Set("bounds", RectList(window->GetBoundsInScreen()));
    base::ListValue tree;
    DescribeTree(window, tree);
    entry.Set("windows", std::move(tree));
    index.Append(std::move(entry));
    // From the compositor: the platform snapshot (PrintWindow) of a cloaked
    // window is empty.
    ui::GrabWindowSnapshotAura(
        window, gfx::Rect(window->bounds().size()),
        base::BindOnce(&WritePicture, output.AppendASCII(file)));
  }
  // Every shown page or popup view from its own surface: popups (<select>,
  // pickers) are surfaces of the renderer inside their window host.
  std::unique_ptr<content::RenderWidgetHostIterator> hosts =
      content::RenderWidgetHost::GetRenderWidgetHosts();
  int views = 0;
  while (content::RenderWidgetHost* host = hosts->GetNextHost()) {
    content::RenderWidgetHostView* view = host->GetView();
    if (!view || !view->IsShowing()) {
      continue;
    }
    const std::string file =
        name + "-view-" + base::NumberToString(views++) + ".png";
    base::DictValue entry;
    entry.Set("file", file);
    entry.Set("bounds", RectList(view->GetViewBounds()));
    index.Append(std::move(entry));
    view->CopyFromSurface(
        gfx::Rect(), gfx::Size(), base::Seconds(2),
        base::BindOnce(&WriteSurface, output.AppendASCII(file)));
  }
  WriteInBackground(output.AppendASCII(name + ".json"),
                    base::WriteJson(index).value_or("[]"));
}

}  // namespace luzarix::dev
