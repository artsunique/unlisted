// The app's window: plain JavaScript over the Tauri commands in src-tauri/src/lib.rs. Texts come from i18n.js.
const { invoke } = window.__TAURI__.core;
const $ = (s, el = document) => el.querySelector(s);
const esc = (v) => String(v ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
let info = null;
let current = 'overview';

function flash(text, bad = false) {
  const box = $('#flash');
  box.textContent = text;
  box.className = bad ? 'bad' : '';
  box.hidden = false;
  clearTimeout(flash.timer);
  flash.timer = setTimeout(() => (box.hidden = true), bad ? 9000 : 4000);
}

async function call(cmd, args) {
  try {
    return await invoke(cmd, args);
  } catch (e) {
    flash(t(String(e)), true); // error codes (E_...) are translated; plain messages come through as they are
    throw e;
  }
}

// A failed command has already been shown in the flash; the rejected promise needs nothing more.
window.addEventListener('unhandledrejection', (e) => e.preventDefault());

const stateBadge = (key) => (key ? `<span class="badge ${esc(key)}">${esc(t('state.' + key))}</span>` : '');

function show(tab) {
  current = tab;
  document.querySelectorAll('nav button').forEach((b) => b.classList.toggle('on', b.dataset.tab === tab));
  document.querySelectorAll('.tab').forEach((s) => s.classList.toggle('on', s.id === tab));
  ({ overview: loadOverview, setup: loadOverview, brokers: loadBrokers, letters: loadRequests, send: loadOverview })[tab]?.();
}
document.querySelectorAll('nav button').forEach((b) => b.addEventListener('click', () => show(b.dataset.tab)));

document.querySelectorAll('[data-lang]').forEach((b) =>
  b.addEventListener('click', () => {
    LANG = b.dataset.lang;
    localStorage.setItem('lang', LANG);
    applyLang();
    fillRegions(true);
    show(current);
  }),
);

document.querySelectorAll('[data-help]').forEach((b) =>
  b.addEventListener('click', () => {
    document.querySelectorAll('[data-help]').forEach((x) => x.classList.toggle('on', x === b));
    document.querySelectorAll('.help-page').forEach((p) => p.classList.toggle('on', p.id === 'help-' + b.dataset.help));
  }),
);

// Links to the web open in the default browser, never inside the app window.
document.addEventListener('click', (e) => {
  const a = e.target.closest('a[data-external]');
  if (!a) return;
  e.preventDefault();
  call('open_url', { url: a.href });
});

function fillRegions(force = false) {
  const region = $('#region');
  if (!info || (region.options.length && !force)) return;
  const chosen = region.value || 'All brokers';
  region.innerHTML = info.regions.map((r) => `<option value="${esc(r)}" ${r === chosen ? 'selected' : ''}>${esc(t('region.' + r))}</option>`).join('');
}

async function loadOverview() {
  info = await call('overview');
  const s = info.status;
  $('#home').textContent = info.home;
  $('#hello').textContent = info.profile
    ? t('overview.hello', { name: info.profile.name, law: I18N[LANG]['law.' + info.law] ?? info.law.toUpperCase().replace(/_/g, ' '), days: info.deadline_days })
    : t('overview.noProfile');
  $('#stats').innerHTML = [
    ['stat.brokers', s.brokers_known], ['stat.withEmail', s.brokers_with_email], ['stat.requests', s.requests],
    ['stat.waiting', s.waiting_to_send], ['stat.overdue', s.overdue],
  ].map(([k, v]) => `<div class="card"><b>${v}</b><span>${esc(t(k))}</span></div>`).join('');
  const rows = Object.entries(s.by_state);
  $('#by-state').innerHTML = rows.length
    ? rows.map(([k, v]) => `<tr><td>${stateBadge(k)}</td><td>${v}</td></tr>`).join('')
    : `<tr><td class="muted">${esc(t('overview.none'))}</td></tr>`;

  const place = $('#place');
  if (!place.options.length) place.innerHTML = info.places.map((p) => `<option value="${p.key}">${esc(p.label)}</option>`).join('');
  const f = $('#profile-form');
  const p = info.profile || { place: 'eu' };
  for (const k of ['name', 'email', 'email2', 'alias_domain', 'city', 'region', 'country', 'place']) f.elements[k].value = p[k] || '';
  f.elements.reply_only.checked = !!p.reply_only;

  fillRegions();

  const m = $('#smtp-form');
  m.elements.host.value = info.smtp.host || '';
  m.elements.port.value = info.smtp.port || '';
  m.elements.user.value = info.smtp.user || '';
  const r = info.smtp_resolved;
  $('#smtp-resolved').textContent = !r ? '' : r.error ? t(r.error) : t('send.resolved', r) + (info.password_saved ? t('send.saved') : '');
  $('#waiting').textContent = t('send.waiting', s.waiting_to_send);
}

$('#profile-form').addEventListener('submit', async (e) => {
  e.preventDefault();
  const f = e.target.elements;
  const input = Object.fromEntries(['name', 'email', 'email2', 'alias_domain', 'city', 'region', 'country', 'place'].map((k) => [k, f[k].value]));
  input.reply_only = f.reply_only.checked;
  const out = await call('save_profile', { input });
  flash(t('setup.saved') + (out.rewritten ? t('setup.rewritten', out.rewritten) : ''));
  loadOverview();
});

async function loadBrokers() {
  if (!info) await loadOverview();
  fillRegions();
  const out = await call('brokers', { region: $('#region').value, text: $('#broker-search').value });
  $('#broker-count').textContent = t('brokers.count', out.total, out.rows.length);
  $('#broker-table tbody').innerHTML = out.rows.map((b) => `<tr>
      <td>${esc(b.name)}${b.business ? ` <span class="muted">(${esc(t('brokers.business'))})</span>` : ''}${b.for_you ? '' : ` <span class="muted">(${esc(t('brokers.notForYou'))})</span>`}</td>
      <td class="small">${esc(b.email || b.form || '–')}</td>
      <td class="small">${esc(b.regions.map((r) => t('region.' + r)).join(', ') || '–')}</td>
      <td>${stateBadge(b.status)}</td>
      <td>${b.status === 'skipped' ? `<button class="btn small" data-unskip="${esc(b.key)}">${esc(t('brokers.unskip'))}</button>` : b.status ? '' : `<button class="btn small" data-skip="${esc(b.key)}">${esc(t('brokers.skip'))}</button>`}</td></tr>`).join('');
}
let searchTimer;
$('#broker-search').addEventListener('input', () => { clearTimeout(searchTimer); searchTimer = setTimeout(loadBrokers, 200); });
$('#region').addEventListener('change', loadBrokers);
$('#broker-table').addEventListener('click', async (e) => {
  const key = e.target.dataset.skip || e.target.dataset.unskip;
  if (!key) return;
  await call('skip_broker', { key, undo: !!e.target.dataset.unskip });
  loadBrokers();
});
$('#write').addEventListener('click', async () => {
  const made = await call('write_letters', { region: $('#region').value, text: $('#broker-search').value });
  flash(t('brokers.written', made.length));
  loadBrokers();
});

async function loadRequests() {
  const rows = await call('requests', { text: $('#request-search').value });
  $('#request-table tbody').innerHTML = rows.map((r) => `<tr data-ref="${esc(r.reference)}" tabindex="0">
      <td><code>${esc(r.reference)}</code></td><td>${esc(r.company)}</td><td>${stateBadge(r.state)}</td><td>${esc(r.sent)}</td><td>${esc(r.due)}</td></tr>`).join('')
    || `<tr><td colspan="5" class="muted">${esc(t('letters.none'))}</td></tr>`;
}
$('#request-search').addEventListener('input', () => { clearTimeout(searchTimer); searchTimer = setTimeout(loadRequests, 200); });
async function openLetter(tr) {
  document.querySelectorAll('#request-table tr').forEach((r) => r.classList.toggle('sel', r === tr));
  const d = await call('request', { reference: tr.dataset.ref });
  const r = d.request;
  const box = $('#letter');
  box.classList.remove('muted');
  box.removeAttribute('data-i18n');
  box.innerHTML = `<dl>
      <dt>${esc(t('letters.from'))}</dt><dd>${esc(d.from)}</dd><dt>${esc(t('letters.to'))}</dt><dd>${esc(d.broker.email || d.form)}</dd>
      <dt>${esc(t('letters.subject'))}</dt><dd>${esc(r.subject)}</dd><dt>${esc(t('letters.state'))}</dt><dd>${stateBadge(r.state)}</dd>
      ${r.draft ? `<dt>${esc(t('letters.draft'))}</dt><dd class="small">${esc(r.draft)}</dd>` : ''}</dl>
    <pre>${esc(r.body)}</pre>
    ${(r.log || []).length ? `<h3>${esc(t('letters.log'))}</h3><pre>${esc(r.log.join('\n'))}</pre>` : ''}`;
}
$('#request-table').addEventListener('click', (e) => { const tr = e.target.closest('tr[data-ref]'); if (tr) openLetter(tr); });
$('#request-table').addEventListener('keydown', (e) => { const tr = e.target.closest('tr[data-ref]'); if (tr && (e.key === 'Enter' || e.key === ' ')) { e.preventDefault(); openLetter(tr); } });
$('#open-outbox').addEventListener('click', () => call('open_outbox'));

$('#smtp-form').addEventListener('submit', async (e) => {
  e.preventDefault();
  const f = e.target.elements;
  await call('save_smtp', { settings: { host: f.host.value.trim(), port: Number(f.port.value) || 0, user: f.user.value.trim() } });
  const button = $('#send-now');
  button.disabled = true;
  button.textContent = t('send.sending');
  try {
    const report = await call('send_letters', { password: f.password.value, remember: f.remember.checked });
    f.password.value = '';
    const lines = [t('send.report', report)];
    if (report.sent.length) lines.push(report.sent.join(', '));
    if (report.stopped) lines.push('', report.stopped);
    $('#send-report').hidden = false;
    $('#send-report').textContent = lines.join('\n');
    flash(report.sent.length ? t('send.done', report.sent.length) : t('send.nothing'), !!report.stopped && !report.sent.length);
  } finally {
    button.disabled = false;
    button.textContent = t('send.now');
    loadOverview();
  }
});
$('#forget').addEventListener('click', async () => { await call('forget_password'); flash(t('send.forgotten')); loadOverview(); });
$('#send-page').addEventListener('click', async () => { const path = await call('open_send_page'); flash(t('send.opened') + path); });
$('#mark-all').addEventListener('click', async () => {
  const rows = await call('requests', { text: '' });
  const refs = rows.filter((r) => r.state === 'draft').map((r) => r.reference);
  if (!refs.length) return flash(t('send.nothingWaiting'));
  if (!confirm(t('send.confirmMark', refs.length))) return;
  await call('mark_sent', { references: refs });
  flash(t('send.marked', refs.length));
  loadOverview();
});

applyLang();
loadOverview();
