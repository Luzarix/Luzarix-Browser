// Tells the page that the extension runs in it, and what its worker saw.
const root = document.documentElement;
root.dataset.extension = chrome.runtime.id;
chrome.runtime.sendMessage('report').then((report) => {
  root.dataset.report = JSON.stringify({...report, content: Object.getOwnPropertyNames(chrome).sort()});
});
