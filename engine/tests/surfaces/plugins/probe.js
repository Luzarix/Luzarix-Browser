// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 27: Chrome's standard plugin list with the built-in PDF viewer (native).

(self.LUZARIX_PROBES ||= {}).plugins = async () => {
  if (!self.navigator.plugins) {
    return null;
  }
  return {names: [...navigator.plugins].map((plugin) => plugin.name),
    mime_types: [...navigator.mimeTypes].map((type) => type.type), pdf_viewer: navigator.pdfViewerEnabled};
};
