// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 25: scrollbar size and native form controls of the OS (native on the model's own OS; windows only).

(self.LUZARIX_PROBES ||= {}).native_theme = async () => {
  if (!self.document || !document.body) {
    return null;
  }
  const box = document.createElement('div');
  box.style.cssText = 'position:absolute;top:-500px;width:100px;height:100px;overflow:scroll';
  const control = (html) => {
    const holder = document.createElement('div');
    holder.innerHTML = html;
    box.appendChild(holder);
    const rect = holder.firstElementChild.getBoundingClientRect();
    return [rect.width, rect.height];
  };
  document.body.appendChild(box);
  try {
    return {
      scrollbar_width: box.offsetWidth - box.clientWidth, scrollbar_height: box.offsetHeight - box.clientHeight,
      checkbox: control('<input type="checkbox">'), button: control('<button>Button</button>'),
      select: control('<select><option>Option</option></select>'), range: control('<input type="range">'),
    };
  } finally {
    box.remove();
  }
};
