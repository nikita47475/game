/* Call openCapybaraMatchFromQr(matchId) after your QR scanner decodes a match. */
function openCapybaraMatchFromQr(matchId) {
  const id = String(matchId || '').trim();
  if (!/^[A-Za-z0-9_-]{1,96}$/.test(id)) throw new Error('Invalid match ID');
  const webUrl = new URL('/match/' + encodeURIComponent(id), 'https://clicker.company47475.com');
  webUrl.searchParams.set('from_qr', '1');
  const appUrl = 'capybara-universe://match/' + encodeURIComponent(id);
  const choice = window.confirm('Открыть матч в Capybara Universe - 47475? Нажмите «Отмена», чтобы продолжить в браузере.');
  if (!choice) { window.location.assign(webUrl.toString()); return; }
  let pageHidden = false;
  const onVisibility = () => { if (document.hidden) pageHidden = true; };
  document.addEventListener('visibilitychange', onVisibility, { once: true });
  window.location.assign(appUrl);
  window.setTimeout(() => {
    document.removeEventListener('visibilitychange', onVisibility);
    if (!pageHidden) window.location.assign(webUrl.toString());
  }, 1400);
}
