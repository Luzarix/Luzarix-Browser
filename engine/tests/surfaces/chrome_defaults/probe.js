// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Settings of a fresh Chrome profile a page can notice: another site's frame has its cookies, and a payment method
// without an app cannot pay.

(self.LUZARIX_PROBES ||= {}).chrome_defaults = async () => {
  if (!self.document) {
    return null;
  }
  const method = [{supportedMethods: 'https://payment.invalid/pay'}];
  const total = {label: 'total', amount: {currency: 'USD', value: '1'}};
  const pays = self.isSecureContext && self === self.top && self.PaymentRequest ?
      await new PaymentRequest(method, {total}).canMakePayment() :
      null;
  return {cookies: navigator.cookieEnabled, storage_access: await document.hasStorageAccess(), pays};
};
