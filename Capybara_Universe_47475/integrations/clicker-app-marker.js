/* UI marker only; do not use for authentication or permissions. Add near the top of CLICKER <head>. */
(() => {
  const params = new URLSearchParams(location.search);
  let appMode = params.get('capybara_app') === '1';
  try {
    if (appMode) sessionStorage.setItem('capybara_universe_app', '1');
    appMode = appMode || sessionStorage.getItem('capybara_universe_app') === '1';
  } catch (_) {}
  if (!appMode) return;
  document.documentElement.dataset.client = 'capybara-universe-app';
  document.documentElement.classList.add('clicker-native-app');
  window.__CAPYBARA_UNIVERSE_APP__ = Object.freeze({
    name: 'Capybara Universe - 47475', kind: 'webview', marker: 'capybara_app', version: '1.0.0'
  });
})();
