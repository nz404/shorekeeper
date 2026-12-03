// ════════════════════════════════════
// STATE
// ════════════════════════════════════
let isAuthenticated = false;
let userRole    = 'guest';
let adminName   = localStorage.getItem('sk_admin_name') || 'Irvan';
localStorage.removeItem('sk_token');
localStorage.removeItem('sk_role');
let ws          = null;
let model       = null;
let msgCounter  = 0;
let autoTTS     = localStorage.getItem('sk_tts') === 'true';
let ttsSpeaking = false;
let ttsUtter    = null;
let isRecording = false;
let recognition = null;
let isLight     = localStorage.getItem('sk_theme') === 'light';
let pingDashboardTimer = null;
let pingDashboardRequest = 0;
let pingDashboardFilter = 'all';
let lastMonitorPanelOpened = null;
let infrastructureRefreshTimer = null;
let uptimeRefreshTimer = null;
let sshMaintenanceRefreshTimer = null;
let sshMaintenancePollTimer = null;
let daylightTimer = null;
let daylightEnabled = localStorage.getItem('sk_auto_daylight') !== 'false';
const DEFAULT_MODEL = { scale: 90, offsetX: 0, offsetY: 0 };
let modelSettings = JSON.parse(localStorage.getItem('sk_model') || JSON.stringify(DEFAULT_MODEL));
if (localStorage.getItem('sk_model_version') !== '3') {
  modelSettings = { ...DEFAULT_MODEL };
  localStorage.setItem('sk_model', JSON.stringify(modelSettings));
  localStorage.setItem('sk_model_version', '3');
}

function removeEmoji(text) {
  return String(text).replace(/[\p{Extended_Pictographic}\uFE0F\u200D]/gu, '');
}

function escapeHtml(value) {
  return String(value).replace(/[&<>"']/g, character => ({
    '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;',
  })[character]);
}
const synth = window.speechSynthesis;

const WORKSPACE_PANEL_IDS = [
  'infrastructure-panel', 'uptime-panel', 'proxmox-panel', 'ping-dashboard-panel',
  'docker-panel', 'ssh-maintenance-panel', 'side-panel',
];

function stopWorkspacePanelTimer(panelId) {
  if (panelId === 'uptime-panel' && uptimeRefreshTimer) {
    clearInterval(uptimeRefreshTimer);
    uptimeRefreshTimer = null;
  }
  if (panelId === 'ping-dashboard-panel' && pingDashboardTimer) {
    clearInterval(pingDashboardTimer);
    pingDashboardTimer = null;
  }
  if (panelId === 'ssh-maintenance-panel' && sshMaintenanceRefreshTimer) {
    clearInterval(sshMaintenanceRefreshTimer);
    sshMaintenanceRefreshTimer = null;
  }
  if (panelId === 'infrastructure-panel' && infrastructureRefreshTimer) {
    clearInterval(infrastructureRefreshTimer);
    infrastructureRefreshTimer = null;
  }
}

function setWorkspacePanel(panelId, open) {
  WORKSPACE_PANEL_IDS.forEach(id => {
    const panel = document.getElementById(id);
    if (!panel) return;
    if (!open || id !== panelId) {
      panel.classList.remove('open', 'side-by-side', 'left-of-panel');
      stopWorkspacePanelTimer(id);
    }
  });
  const activePanel = document.getElementById(panelId);
  if (activePanel) activePanel.classList.toggle('open', open);
}

// ── ICON HELPER ──
function uiIcon(name, className = 'ui-icon') {
  return `<svg class="${className}" aria-hidden="true"><use href="#i-${name}"></use></svg>`;
}

// ════════════════════════════════════
// AUTH
// ════════════════════════════════════
async function checkAuth() {
  try {
    const r = await fetch('/api/verify');
    const d = await r.json();
    if (d.ok) {
      isAuthenticated = true;
      userRole = 'admin';
      showApp();
    } else {
      isAuthenticated = false;
      showLogin();
    }
  } catch {
    isAuthenticated = false;
    showLogin();
  }
}

function showLogin() {
  document.getElementById('login-screen').style.display = 'flex';
  document.getElementById('app').style.display = 'none';
}

function showApp() {
  document.getElementById('login-screen').style.display = 'none';
  document.getElementById('app').style.display = 'block';
  applyTheme();
  loadSavedBg();
  loadSavedSettings();
  initDaylight();
  // Tutup WS lama dulu sebelum buat baru
  if (ws) { try { ws.close(); } catch {} ws = null; }
  // Reset chat history saat login baru
  const msgs = document.getElementById('msgs');
  if (msgs) msgs.innerHTML = `<div class="m a"><div class="sn">Shorekeeper</div>Sistem telah aktif, Kak ${escapeHtml(adminName)}. Saya siap membantu menjaga layanan tetap berjalan.</div>`;
  initWS();
  initMMD3D();
  initVoice();
  initQA();
  setTimeout(loadMood, 2000);
  document.getElementById('tts-toggle').innerHTML = uiIcon(autoTTS ? 'volume' : 'volume-off');
  document.getElementById('tts-toggle').title = autoTTS ? 'Audio aktif' : 'Audio mati';
  if (autoTTS) document.getElementById('tts-toggle').classList.add('on');
}

function applyRoleRestrictions() {
  const dockerPanel = document.getElementById('docker-panel');
  if (dockerPanel) dockerPanel.classList.remove('open');
}

document.getElementById('login-btn').addEventListener('click', async () => {
  const button = document.getElementById('login-btn');
  const pw = document.getElementById('pw-input').value;
  if (!pw) return;
  const un = document.getElementById('un-input').value.trim();
  if (!un) { document.getElementById('login-err').textContent = 'Username tidak boleh kosong.'; return; }
  button.disabled = true;
  try {
    const r = await fetch('/api/login', {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ username: un, password: pw })
    });
    const d = await r.json();
    if (d.ok) {
      isAuthenticated = true;
      userRole = 'admin';
      document.getElementById('login-err').textContent = '';
      showApp();
    } else {
      document.getElementById('login-err').textContent = d.message || 'Username atau password salah.';
    }
  } catch {
    document.getElementById('login-err').textContent = 'Tidak dapat terhubung ke server.';
  } finally {
    button.disabled = false;
  }
});
document.getElementById('pw-input').addEventListener('keydown', e => {
  if (e.key === 'Enter') document.getElementById('login-btn').click();
});
document.getElementById('un-input').addEventListener('keydown', e => {
  if (e.key === 'Enter') document.getElementById('pw-input').focus();
});

// ════════════════════════════════════
// WEBSOCKET
// ════════════════════════════════════
const msgs = document.getElementById('msgs');
const typ  = document.getElementById('typ');
const dot  = document.getElementById('dot');
const inp  = document.getElementById('inp');

function initWS() {
  const proto = location.protocol === 'https:' ? 'wss' : 'ws';
  ws = new WebSocket(`${proto}://${location.host}/ws`);
  ws.onopen = () => ws.send(JSON.stringify({ type: 'auth' }));
  ws.onmessage = e => {
    const msg = JSON.parse(e.data);
    if (msg.type === 'auth') {
      if (msg.ok) {
        dot.classList.add('on');
        // Update role dan nama dari server response
        userRole  = 'admin';
        if (msg.adminName) {
          adminName = msg.adminName;
          localStorage.setItem('sk_admin_name', adminName);
        }
        applyRoleRestrictions();
        // Apply mood dari auth response
        if (msg.mood) applyMood(msg.mood, msg.expression, msg.moodLabel);
      } else {
        isAuthenticated = false;
        showLogin();
      }
    }

    if (msg.type === 'typing') { typ.style.display = msg.status ? 'block' : 'none'; msgs.scrollTop = msgs.scrollHeight; }
    if (msg.type === 'chat' && msg.role === 'assistant') {
      addMsg('a', 'Shorekeeper', removeEmoji(msg.content));
      if (msg.expression) triggerExp(msg.expression);
      else autoExpression(msg.content);
      if (model) model.motion('Talk', Math.min(12_000, 2500 + msg.content.length * 35));
    }
    if (msg.type === 'error') addMsg('a', 'System', msg.message);

    if (msg.type === 'mood_update') {
      applyMood(msg.mood, msg.expression, msg.label);
    }
  };
  ws.onclose = () => {
    dot.classList.remove('on');
    // Hanya reconnect kalau masih login
    if (isAuthenticated) setTimeout(initWS, 3000);
  };
}

function addMsg(role, sender, text) {
  typ.style.display = 'none';
  if (role === 'a') text = removeEmoji(text);
  const id = `msg-${++msgCounter}`;
  const d  = document.createElement('div');
  d.className = `m ${role}`;
  d.id = id;
  const ttsBtn = role === 'a'
    ? `<div class="msg-actions"><button class="tts-btn" onclick="playTTS('${id}',this)" data-text="${escapeHtml(text.slice(0,300))}">${uiIcon('volume')} Dengar</button></div>`
    : '';
  d.innerHTML = `<div class="sn">${escapeHtml(sender)}</div>${fmt(text)}${ttsBtn}`;
  msgs.appendChild(d);
  msgs.scrollTop = msgs.scrollHeight;
  if (role === 'a' && autoTTS) setTimeout(() => { const btn = d.querySelector('.tts-btn'); if (btn) playTTS(id, btn); }, 300);
}

function fmt(t) {
  return escapeHtml(t)
    .replace(/\*\*(.+?)\*\*/g,'<strong>$1</strong>')
    .replace(/`([^`]+)`/g,'<code>$1</code>')
    .replace(/\n/g,'<br>');
}

// Autocomplete hint untuk command
document.addEventListener('DOMContentLoaded', () => {
  const inp = document.getElementById('inp');
  if (!inp) return;
  inp.addEventListener('input', function() {
    const val = this.value;
    if (val === '/') {
      // Tampilkan mini hint
      showCommandHint();
    } else if (!val.startsWith('/')) {
      hideCommandHint();
    }
  });
  inp.addEventListener('keydown', function(e) {
    if (e.key === 'Escape') hideCommandHint();
  });
});

const COMMANDS = ['/help', '/ping', '/proxmox', '/ssh', '/docker', '/laporan'];
let hintShown = false;

function showCommandHint() {
  if (hintShown) return;
  hintShown = true;
  const area = document.getElementById('inp-area');
  if (!area || document.getElementById('cmd-hint')) return;
  const hint = document.createElement('div');
  hint.id = 'cmd-hint';
  hint.style.cssText = 'position:absolute;bottom:100%;left:0;right:0;background:var(--bg-panel);border:1px solid var(--border);border-radius:8px 8px 0 0;padding:6px 12px;font-size:11px;color:var(--text-muted);display:flex;gap:8px;flex-wrap:wrap;z-index:10;';
  hint.innerHTML = COMMANDS.map(c =>
    `<span style="cursor:pointer;color:var(--accent);padding:2px 6px;background:var(--bg-btn);border-radius:4px" onclick="document.getElementById('inp').value='${c} ';document.getElementById('inp').focus();hideCommandHint()">${c}</span>`
  ).join('');
  area.style.position = 'relative';
  area.prepend(hint);
}

function hideCommandHint() {
  hintShown = false;
  document.getElementById('cmd-hint')?.remove();
}

function send() {
  const text = inp.value.trim();
  if (!text || !ws || ws.readyState !== 1) return;
  const sender = userRole === 'admin' ? `Kak ${adminName}` : 'Guest';
  addMsg('u', sender, text);
  ws.send(JSON.stringify({ type: 'chat', content: text }));
  inp.value = '';
  inp.style.height = 'auto';
}

document.getElementById('sbtn').addEventListener('click', send);
inp.addEventListener('touchstart', () => inp.focus(), { passive: true });
inp.addEventListener('click', () => inp.focus());
inp.addEventListener('keydown', e => { if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); send(); } });
inp.addEventListener('input', () => { inp.style.height = 'auto'; inp.style.height = Math.min(inp.scrollHeight,110)+'px'; });

// ════════════════════════════════════
// QUICK ACTIONS TOGGLE
// ════════════════════════════════════
let qaVisible = localStorage.getItem('sk_qa') !== 'false';

function initQA() {
  const savedCategory = ['monitoring', 'servers', 'personal'].includes(localStorage.getItem('sk_qa_category'))
    ? localStorage.getItem('sk_qa_category')
    : 'monitoring';
  const categoryButton = document.querySelector(`.qa-category[data-category="${savedCategory}"]`)
    || document.querySelector('.qa-category[data-category="monitoring"]');
  if (categoryButton) setQACategory(categoryButton.dataset.category, categoryButton);
  if (!qaVisible) {
    document.getElementById('qa-menu').classList.add('hidden');
    document.getElementById('qa-toggle-icon').classList.add('collapsed');
  }
  document.getElementById('qa-header').setAttribute('aria-expanded', String(qaVisible));
}

function toggleQA() {
  qaVisible = !qaVisible;
  localStorage.setItem('sk_qa', qaVisible);
  document.getElementById('qa-menu').classList.toggle('hidden', !qaVisible);
  document.getElementById('qa-toggle-icon').classList.toggle('collapsed', !qaVisible);
  document.getElementById('qa-header').setAttribute('aria-expanded', String(qaVisible));
}

function setQACategory(category, button) {
  if (!['monitoring', 'servers', 'personal'].includes(category)) category = 'monitoring';
  document.querySelectorAll('.qa-category').forEach(tab => {
    const active = tab === button;
    tab.classList.toggle('active', active);
    tab.setAttribute('aria-selected', String(active));
  });
  document.querySelectorAll('.qa-group').forEach(group => {
    group.hidden = group.dataset.category !== category;
  });
  localStorage.setItem('sk_qa_category', category);
}

function openSidePanelTab(tab, button) {
  const panel = document.getElementById('side-panel');
  if (!panel.classList.contains('open')) toggleSidePanel();
  const tabButton = [...document.querySelectorAll('.sp-tab')]
    .find(element => element.getAttribute('onclick')?.includes(`'${tab}'`));
  if (tabButton) switchTab(tab, tabButton);
  if (button) {
    document.querySelectorAll('.qa-btn').forEach(item => item.classList.remove('active'));
    button.classList.add('active');
    setTimeout(() => button.classList.remove('active'), 1200);
  }
}

// ════════════════════════════════════
// QUICK ACTIONS
// ════════════════════════════════════
const QA_LABELS = {
  status:'Cek Status Server', proxmox:'Lihat Proxmox',
  monitor:'Laporan Monitor', ssh:'Daftar Alias SSH',
  laporan:'Laporan Infrastruktur', troubleshoot:'Troubleshoot',
};

function quickAction(key, el) {
  if (!ws || ws.readyState !== 1) return;
  document.querySelectorAll('.qa-btn').forEach(b => b.classList.remove('active'));
  if (el) { el.classList.add('active'); setTimeout(() => el.classList.remove('active'), 2000); }
  addMsg('u', `Kak ${adminName}`, QA_LABELS[key]);
  if (key === 'troubleshoot') {
    ws.send(JSON.stringify({ type: 'chat', content: 'Server apa saja yang bisa saya troubleshoot?' }));
  } else {
    ws.send(JSON.stringify({ type: 'action', action: key }));
  }
}

// ════════════════════════════════════
// INFRASTRUCTURE MONITOR
// ════════════════════════════════════
async function toggleInfrastructurePanel(button) {
  if (userRole !== 'admin') return;
  const panel = document.getElementById('infrastructure-panel');
  if (!panel) return;
  const opening = !panel.classList.contains('open');
  setWorkspacePanel('infrastructure-panel', opening);
  document.querySelectorAll('.qa-btn').forEach(item => item.classList.remove('active'));
  if (opening && button) button.classList.add('active');
  if (!opening) return;
  await loadInfrastructureDashboard();
  if (panel.classList.contains('open')) {
    if (infrastructureRefreshTimer) clearInterval(infrastructureRefreshTimer);
    infrastructureRefreshTimer = setInterval(() => {
      if (panel.classList.contains('open')) loadInfrastructureDashboard(true);
    }, 30_000);
  }
}

async function loadInfrastructureDashboard(silent = false) {
  const report = document.getElementById('infrastructure-report');
  if (!report) return;
  if (!silent) report.textContent = 'Memuat laporan...';
  try {
    const response = await fetch(`/api/monitoring/infrastructure?includeReport=${silent ? 'false' : 'true'}`);
    const data = await response.json();
    if (!response.ok || !data.ok) throw new Error(data.message || 'Gagal memuat monitoring.');

    const monitored = new Set(data.monitoredAliases.map(alias => String(alias).toLowerCase()));
    const onlineDevices = data.snmpDevices.filter(device => device.monitor_enabled && device.status === 'up').length;
    const enabledDevices = data.snmpDevices.filter(device => device.monitor_enabled).length;
    document.getElementById('infrastructure-summary').innerHTML = `
      <div class="infrastructure-stat"><strong>${monitored.size}</strong><span>SSH dipantau</span></div>
      <div class="infrastructure-stat"><strong>${enabledDevices}</strong><span>SNMP aktif</span></div>
      <div class="infrastructure-stat"><strong>${onlineDevices}</strong><span>SNMP online</span></div>`;

    const servers = document.getElementById('infrastructure-servers');
    servers.innerHTML = data.aliases.length
      ? data.aliases.map(server => {
          const enabled = monitored.has(String(server.alias).toLowerCase());
          return `<article class="infrastructure-card">
            <div class="infrastructure-device">
              <span class="infrastructure-status ${enabled ? 'enabled' : 'disabled'}"></span>
              <div><strong>${escapeHtml(server.alias)}</strong><small>${escapeHtml(server.host)}</small></div>
            </div>
            <div class="infrastructure-card-actions compact">
              <button type="button" class="infrastructure-toggle ${enabled ? 'selected' : ''}" data-monitor-server="${escapeHtml(server.alias)}">${enabled ? 'Dipantau' : 'Aktifkan'}</button>
              <button type="button" class="infrastructure-delete" data-ssh-delete="${escapeHtml(server.alias)}">Hapus</button>
            </div>
          </article>`;
        }).join('')
      : '<p class="infrastructure-empty">Belum ada alias SSH. Tambahkan server melalui Telegram untuk mulai memantau.</p>';
    servers.querySelectorAll('[data-monitor-server]').forEach(button => {
      button.addEventListener('click', () => setInfrastructureServerMonitoring(
        button.dataset.monitorServer,
        !button.classList.contains('selected'),
        button,
      ));
    });
    servers.querySelectorAll('[data-ssh-delete]').forEach(button => {
      button.addEventListener('click', () => deleteSSHServer(button.dataset.sshDelete));
    });

    const snmp = document.getElementById('infrastructure-snmp');
    snmp.innerHTML = data.snmpDevices.length
      ? data.snmpDevices.map(device => {
          const active = Boolean(device.monitor_enabled);
          const isUp = device.status === 'up';
          const kind = /mikrotik|routeros/i.test(device.sys_descr || '') ? 'MikroTik / RouterOS' : 'SNMP';
          return `<article class="infrastructure-card snmp-card">
            <div class="infrastructure-device">
              <span class="infrastructure-status ${isUp ? 'enabled' : device.status === 'down' ? 'disabled' : ''}"></span>
              <div><strong>${escapeHtml(device.alias)}</strong><small>${escapeHtml(device.host)}:${Number(device.port)} · ${kind} · ${device.version.toUpperCase()}</small></div>
            </div>
            <div class="snmp-metrics">
              <span>CPU <b>${device.cpu_percent == null ? '—' : `${Number(device.cpu_percent)}%`}</b></span>
              <span>RAM <b>${device.memory_percent == null ? '—' : `${Number(device.memory_percent)}%`}</b></span>
              <span>RX/TX <b>${escapeHtml(device.rx_rate)} / ${escapeHtml(device.tx_rate)}</b></span>
              <span>Uptime <b>${escapeHtml(device.uptime || '—')}</b></span>
            </div>
            ${device.last_error ? `<p class="infrastructure-error">${escapeHtml(device.last_error)}</p>` : ''}
            <div class="infrastructure-card-actions">
              <button type="button" class="infrastructure-toggle ${active ? 'selected' : ''}" data-snmp-toggle="${Number(device.id)}" data-enabled="${active}">${active ? 'Jeda monitor' : 'Aktifkan monitor'}</button>
              <button type="button" class="infrastructure-delete" data-snmp-delete="${Number(device.id)}">Hapus</button>
            </div>
          </article>`;
        }).join('')
      : '<p class="infrastructure-empty">Belum ada perangkat SNMP. Tambahkan router MikroTik atau perangkat SNMP di atas.</p>';
    snmp.querySelectorAll('[data-snmp-toggle]').forEach(button => {
      button.addEventListener('click', () => setSnmpMonitoring(
        Number(button.dataset.snmpToggle),
        button.dataset.enabled !== 'true',
      ));
    });
    snmp.querySelectorAll('[data-snmp-delete]').forEach(button => {
      button.addEventListener('click', () => deleteSnmpDevice(Number(button.dataset.snmpDelete)));
    });
    if (data.report !== null && data.report !== undefined) {
      report.textContent = String(data.report || 'Belum ada data monitor.')
        .replace(/\*|`/g, '')
        .trim();
    }
  } catch (error) {
    console.error('Gagal memuat dashboard monitoring:', error);
    report.textContent = `Pembaruan monitoring gagal: ${error.message || 'Data tidak tersedia.'}`;
    if (!silent) {
      document.getElementById('infrastructure-servers').innerHTML = '';
      document.getElementById('infrastructure-snmp').innerHTML = '';
    }
  }
}

async function setInfrastructureServerMonitoring(alias, enabled, button) {
  button.disabled = true;
  try {
    const response = await fetch('/api/monitoring/servers', {
      method: 'PUT',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ alias, enabled }),
    });
    const data = await response.json();
    if (!response.ok || !data.ok) throw new Error(data.message || 'Pengaturan server gagal disimpan.');
    await loadInfrastructureDashboard(false);
  } catch (error) {
    window.alert(error.message || 'Tidak dapat mengubah status monitor server.');
  } finally {
    button.disabled = false;
  }
}

function toggleSSHServerForm(forceOpen) {
  const form = document.getElementById('ssh-server-form');
  const opening = forceOpen ?? form.hidden;
  form.hidden = !opening;
  if (opening) form.elements.alias.focus();
  else {
    form.reset();
    document.getElementById('ssh-server-form-message').textContent = '';
  }
}

async function submitSSHServer(event) {
  event.preventDefault();
  const form = event.currentTarget;
  const button = form.querySelector('[type="submit"]');
  const message = document.getElementById('ssh-server-form-message');
  const payload = Object.fromEntries(new FormData(form).entries());
  button.disabled = true;
  message.textContent = 'Memverifikasi koneksi SSH dan distro Linux...';
  try {
    const response = await fetch('/api/ssh/aliases', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(payload),
    });
    const data = await response.json();
    if (!response.ok || !data.ok) throw new Error(data.message || 'Server gagal disimpan.');
    form.reset();
    message.textContent = `Server tersimpan · ${data.distribution} · package manager ${data.packageManager}.`;
    await loadInfrastructureDashboard(false);
  } catch (error) {
    message.textContent = error.message || 'Koneksi SSH gagal.';
  } finally {
    button.disabled = false;
  }
}

async function deleteSSHServer(alias) {
  if (!alias || !window.confirm(`Hapus alias SSH "${alias}"? Server ini juga akan dikeluarkan dari pemantauan.`)) return;
  try {
    const response = await fetch(`/api/ssh/aliases/${encodeURIComponent(alias)}`, { method: 'DELETE' });
    const data = await response.json();
    if (!response.ok || !data.ok) throw new Error(data.message || 'Alias SSH gagal dihapus.');
    await loadInfrastructureDashboard(false);
  } catch (error) {
    window.alert(error.message || 'Tidak dapat menghapus alias SSH.');
  }
}

function toggleSnmpForm(forceOpen) {
  const form = document.getElementById('snmp-device-form');
  const opening = forceOpen ?? form.hidden;
  form.hidden = !opening;
  if (opening) form.elements.alias.focus();
  else {
    form.reset();
    updateSnmpFormVersion('v2c');
    document.getElementById('snmp-form-message').textContent = '';
  }
}

function updateSnmpFormVersion(version) {
  document.getElementById('snmp-v2-fields').hidden = version !== 'v2c';
  document.getElementById('snmp-v3-fields').hidden = version !== 'v3';
  document.getElementById('snmp-device-form').elements.community.required = version === 'v2c';
  document.getElementById('snmp-device-form').elements.v3_user.required = version === 'v3';
  document.getElementById('snmp-device-form').elements.auth_key.required = version === 'v3';
  document.getElementById('snmp-device-form').elements.priv_key.required = version === 'v3';
}

async function submitSnmpDevice(event) {
  event.preventDefault();
  const form = event.currentTarget;
  const button = form.querySelector('[type="submit"]');
  const message = document.getElementById('snmp-form-message');
  const payload = Object.fromEntries(new FormData(form).entries());
  button.disabled = true;
  message.textContent = 'Menguji koneksi SNMP...';
  try {
    const response = await fetch('/api/monitoring/snmp', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(payload),
    });
    const data = await response.json();
    if (!response.ok || !data.ok) throw new Error(data.message || 'Perangkat gagal disimpan.');
    form.reset();
    updateSnmpFormVersion('v2c');
    message.textContent = 'Koneksi berhasil dan perangkat tersimpan.';
    await loadInfrastructureDashboard(false);
  } catch (error) {
    message.textContent = error.message || 'Koneksi SNMP gagal.';
  } finally {
    button.disabled = false;
  }
}

async function setSnmpMonitoring(id, enabled) {
  try {
    const response = await fetch(`/api/monitoring/snmp/${id}`, {
      method: 'PUT',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ enabled }),
    });
    const data = await response.json();
    if (!response.ok || !data.ok) throw new Error(data.message || 'Status monitor SNMP gagal diperbarui.');
    await loadInfrastructureDashboard(false);
  } catch (error) {
    window.alert(error.message || 'Tidak dapat mengubah status monitor SNMP.');
  }
}

async function deleteSnmpDevice(id) {
  if (!Number.isSafeInteger(id) || id < 1 || !window.confirm('Hapus perangkat SNMP ini dari Shorekeeper?')) return;
  try {
    const response = await fetch(`/api/monitoring/snmp/${id}`, { method: 'DELETE' });
    const data = await response.json();
    if (!response.ok || !data.ok) throw new Error(data.message || 'Perangkat gagal dihapus.');
    await loadInfrastructureDashboard(true);
  } catch (error) {
    window.alert(error.message || 'Tidak dapat menghapus perangkat SNMP.');
  }
}

// ════════════════════════════════════
// DOCKER PANEL
// ════════════════════════════════════
async function toggleProxmoxPanel(button) {
  const panel = document.getElementById('proxmox-panel');
  if (!panel) return;
  const opening = !panel.classList.contains('open');
  setWorkspacePanel('proxmox-panel', opening);
  document.querySelectorAll('.qa-btn').forEach(item => item.classList.remove('active'));
  if (opening && button) button.classList.add('active');
  if (opening) await loadProxmoxPanel();
}

async function loadProxmoxPanel() {
  const clustersElement = document.getElementById('proxmox-clusters');
  const resourcesElement = document.getElementById('proxmox-resources');
  if (!clustersElement || !resourcesElement) return;
  clustersElement.textContent = 'Memuat cluster...';
  resourcesElement.textContent = 'Memuat VM dan container...';
  try {
    const [clusterResponse, resourceResponse] = await Promise.all([
      fetch('/api/proxmox/clusters'),
      fetch('/api/proxmox/resources'),
    ]);
    const [clusterData, resourceData] = await Promise.all([
      clusterResponse.json(),
      resourceResponse.json(),
    ]);
    if (!clusterResponse.ok || !clusterData.ok) {
      throw new Error(clusterData.message || 'Gagal memuat daftar cluster.');
    }
    if (!resourceResponse.ok || !resourceData.ok) {
      throw new Error(resourceData.message || 'Gagal memuat daftar resource.');
    }

    clustersElement.innerHTML = clusterData.clusters.length
      ? clusterData.clusters.map(cluster => `
          <div class="proxmox-item">
            <div><strong>${escapeHtml(cluster.name)}</strong><span>${escapeHtml(cluster.host)}:${Number(cluster.port)}</span></div>
            <button type="button" class="danger" data-proxmox-delete="${Number(cluster.id)}" data-proxmox-name="${escapeHtml(cluster.name)}">Hapus</button>
          </div>`).join('')
      : '<p>Belum ada cluster.</p>';
    clustersElement.querySelectorAll('[data-proxmox-delete]').forEach(button => {
      button.addEventListener('click', () => deleteProxmoxCluster(
        Number(button.dataset.proxmoxDelete),
        button.dataset.proxmoxName,
      ));
    });

    resourcesElement.innerHTML = resourceData.resources.length
      ? resourceData.resources.map(resource => `
          <div class="proxmox-item">
            <div><strong>${escapeHtml(resource.name || `VM ${resource.vmid}`)}</strong><span>${escapeHtml(resource.clusterName)} · ${escapeHtml(resource.node)} · ${escapeHtml(resource.type)}</span></div>
            <span class="proxmox-status ${resource.status === 'running' ? 'online' : 'offline'}">${escapeHtml(resource.status)}</span>
          </div>`).join('')
      : '<p>Belum ada VM atau container.</p>';
  } catch (error) {
    clustersElement.textContent = error.message || 'Gagal memuat data Proxmox.';
    resourcesElement.textContent = 'Data resource tidak tersedia.';
  }
}

async function deleteProxmoxCluster(id, name) {
  if (!Number.isSafeInteger(id) || id <= 0 || !window.confirm(`Hapus cluster "${name}"?`)) return;
  try {
    const response = await fetch(`/api/proxmox/clusters/${id}`, { method: 'DELETE' });
    const data = await response.json();
    if (!response.ok || !data.ok) throw new Error(data.message || 'Gagal menghapus cluster.');
    await loadProxmoxPanel();
  } catch (error) {
    window.alert(error.message || 'Tidak dapat menghapus cluster.');
  }
}

async function toggleDockerPanel() {
  const panel = document.getElementById('docker-panel');
  const opening = !panel.classList.contains('open');
  setWorkspacePanel('docker-panel', opening);
  if (opening) loadDockerServers();
}

async function loadDockerServers() {
  const r = await fetch('/api/docker/servers');
  if (!r.ok) return;
  const data = await r.json();
  const sel  = document.getElementById('docker-server-select');
  sel.innerHTML = '<option value="">— Pilih Server —</option>';
  (data.aliases || []).forEach(a => {
    const opt = document.createElement('option');
    opt.value = a.alias;
    opt.textContent = `${a.alias} (${a.host})`;
    sel.appendChild(opt);
  });
}

async function loadDockerContainers(alias) {
  const body = document.getElementById('docker-body');
  body.innerHTML = '<div style="color:var(--text-muted);font-size:13px;padding:10px">Memuat container...</div>';

  const r = await fetch('/api/docker/containers', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ alias })
  });
  const data = await r.json();

  if (!data.ok) {
    body.innerHTML = `<div style="color:#e05555;font-size:13px;padding:10px">${escapeHtml(data.message)}</div>`;
    return;
  }

  if (!data.containers.length) {
    body.innerHTML = '<div style="color:var(--text-muted);font-size:13px;padding:10px">Tidak ada container.</div>';
    return;
  }

  body.innerHTML = data.containers.map(c => {
    const containerId = escapeHtml(c.id);
    return `
    <div class="dock-item">
      <div class="dk-name">
        <span class="dk-status ${c.running ? 'on' : 'off'}"></span>${escapeHtml(c.name)}
      </div>
      <div class="dk-image">${escapeHtml(c.image)}</div>
      <div class="dk-btns">
        ${c.running
          ? `<button class="dk-btn danger" data-docker-action="stop" data-container-id="${containerId}">${uiIcon('stop')} Stop</button>
             <button class="dk-btn" data-docker-action="restart" data-container-id="${containerId}">${uiIcon('refresh')} Restart</button>`
          : `<button class="dk-btn" data-docker-action="start" data-container-id="${containerId}">${uiIcon('play')} Start</button>`
        }
        <button class="dk-btn" data-docker-logs="${containerId}">${uiIcon('logs')} Logs</button>
      </div>
    </div>
  `;
  }).join('');
  body.querySelectorAll('[data-docker-action]').forEach(button => {
    button.addEventListener('click', () => dockerAction(alias, button.dataset.containerId, button.dataset.dockerAction, button));
  });
  body.querySelectorAll('[data-docker-logs]').forEach(button => {
    button.addEventListener('click', () => showDockerLogs(alias, button.dataset.dockerLogs));
  });
}

async function dockerAction(alias, id, action, btn) {
  btn.disabled = true;
  const previousLabel = btn.innerHTML;
  btn.innerHTML = uiIcon('refresh');
  try {
    const r = await fetch('/api/docker/action', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ alias, containerId: id, action })
    });
    const data = await r.json();
    if (!r.ok || !data.ok) throw new Error(data.message || 'Aksi Docker gagal.');
    const sel = document.getElementById('docker-server-select');
    if (sel?.value) setTimeout(() => loadDockerContainers(sel.value), 1500);
  } catch (error) {
    btn.disabled = false;
    btn.innerHTML = previousLabel;
    window.alert(error.message || 'Tidak dapat menjalankan aksi Docker.');
  }
}

async function showDockerLogs(alias, id) {
  const body = document.getElementById('docker-body');
  body.innerHTML = '<div style="color:var(--text-muted);font-size:13px;padding:10px">Memuat logs...</div>';
  const r = await fetch('/api/docker/logs', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ alias, containerId: id })
  });
  const data = await r.json();
  const logs = data.logs || 'Tidak ada logs.';
  body.innerHTML = `
    <button class="dk-btn" onclick="loadDockerContainers(document.getElementById('docker-server-select').value)" style="margin-bottom:8px">${uiIcon('back')} Kembali</button>
    <pre style="font-size:11px;color:var(--text-sec);white-space:pre-wrap;word-break:break-all">${escapeHtml(String(logs).slice(-2000))}</pre>
  `;
}

async function toggleSSHMaintenance(button) {
  const panel = document.getElementById('ssh-maintenance-panel');
  if (!panel) return;
  const opening = !panel.classList.contains('open');
  setWorkspacePanel('ssh-maintenance-panel', opening);
  document.querySelectorAll('.qa-btn').forEach(item => item.classList.remove('active'));
  if (opening && button) button.classList.add('active');
  if (sshMaintenanceRefreshTimer) clearInterval(sshMaintenanceRefreshTimer);
  if (!opening) return;
  await loadSSHMaintenance();
  sshMaintenanceRefreshTimer = setInterval(refreshSSHMaintenanceRuns, 30_000);
}

async function loadSSHMaintenance() {
  const aliasesContainer = document.getElementById('ssh-maintenance-aliases');
  const message = document.getElementById('ssh-maintenance-message');
  try {
    const response = await fetch('/api/ssh-maintenance');
    const data = await response.json();
    if (!response.ok || !data.ok) throw new Error(data.message || 'Gagal memuat konfigurasi maintenance.');
    const selected = new Set(data.config.aliases);
    aliasesContainer.replaceChildren();
    if (!data.aliases.length) {
      const empty = document.createElement('p');
      empty.className = 'ssh-maintenance-empty';
      empty.textContent = 'Belum ada alias SSH. Tambahkan alias melalui menu SSH terlebih dahulu.';
      aliasesContainer.appendChild(empty);
    }
    data.aliases.forEach(server => {
      const label = document.createElement('label');
      label.className = 'ssh-maintenance-alias';
      const checkbox = document.createElement('input');
      checkbox.type = 'checkbox';
      checkbox.value = server.alias;
      checkbox.checked = selected.has(server.alias);
      const caption = document.createElement('span');
      caption.textContent = `${server.alias} · ${server.host}`;
      label.append(checkbox, caption);
      aliasesContainer.appendChild(label);
    });
    document.getElementById('ssh-maintenance-enabled').checked = data.config.enabled;
    document.getElementById('ssh-maintenance-interval').value = String(data.config.intervalDays);
    renderSSHMaintenanceRuns(data.runs);
    message.textContent = `Preset tetap: apt-get update + upgrade · ${data.schedule}`;
  } catch (error) {
    message.textContent = error.message || 'Gagal memuat maintenance SSH.';
  }
}

function getSelectedMaintenanceAliases() {
  return [...document.querySelectorAll('#ssh-maintenance-aliases input:checked')].map(input => input.value);
}

async function refreshSSHMaintenanceRuns() {
  try {
    const response = await fetch('/api/ssh-maintenance/runs');
    const data = await response.json();
    if (!response.ok || !data.ok) throw new Error(data.message || 'Gagal memuat hasil maintenance.');
    renderSSHMaintenanceRuns(data.runs);
  } catch (error) {
    document.getElementById('ssh-maintenance-message').textContent = error.message || 'Gagal memuat hasil maintenance.';
  }
}

async function saveSSHMaintenanceConfig() {
  const message = document.getElementById('ssh-maintenance-message');
  const selectedAliases = getSelectedMaintenanceAliases();
  try {
    const response = await fetch('/api/ssh-maintenance/config', {
      method: 'PUT',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        enabled: document.getElementById('ssh-maintenance-enabled').checked,
        selectedAliases,
        intervalDays: Number(document.getElementById('ssh-maintenance-interval').value),
      }),
    });
    const data = await response.json();
    if (!response.ok || !data.ok) throw new Error(data.message || 'Gagal menyimpan jadwal.');
    message.textContent = 'Jadwal dan pilihan host berhasil disimpan.';
  } catch (error) {
    message.textContent = error.message || 'Gagal menyimpan jadwal.';
  }
}

async function runSSHPackageUpgrade() {
  const aliases = getSelectedMaintenanceAliases();
  const message = document.getElementById('ssh-maintenance-message');
  if (!aliases.length) {
    message.textContent = 'Pilih minimal satu host terlebih dahulu.';
    return;
  }
  if (!window.confirm(`Jalankan apt-get update dan upgrade pada ${aliases.join(', ')}?`)) return;
  try {
    const response = await fetch('/api/ssh-maintenance/run', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ aliases }),
    });
    const data = await response.json();
    if (!response.ok || !data.ok) throw new Error(data.message || 'Gagal memulai maintenance.');
    message.textContent = 'Pembaruan dimulai. Host dijalankan satu per satu; hasil akan muncul di bawah.';
    await pollSSHMaintenanceRun(data.runId);
  } catch (error) {
    message.textContent = error.message || 'Gagal menjalankan maintenance.';
  }
}

async function pollSSHMaintenanceRun(runId) {
  if (sshMaintenancePollTimer) clearTimeout(sshMaintenancePollTimer);
  try {
    const response = await fetch(`/api/ssh-maintenance/runs/${encodeURIComponent(runId)}`);
    const data = await response.json();
    if (!response.ok || !data.ok) throw new Error(data.message || 'Gagal mengambil hasil maintenance.');
    renderSSHMaintenanceRuns(data.runs);
    if (data.runs.some(run => run.status === 'queued' || run.status === 'running')) {
      sshMaintenancePollTimer = setTimeout(() => pollSSHMaintenanceRun(runId), 5000);
    }
  } catch (error) {
    document.getElementById('ssh-maintenance-message').textContent = error.message || 'Gagal mengambil hasil maintenance.';
  }
}

function renderSSHMaintenanceRuns(runs) {
  const container = document.getElementById('ssh-maintenance-runs');
  container.replaceChildren();
  if (!runs.length) {
    const empty = document.createElement('p');
    empty.className = 'ssh-maintenance-empty';
    empty.textContent = 'Belum ada hasil maintenance.';
    container.appendChild(empty);
    return;
  }
  runs.forEach(run => {
    const article = document.createElement('article');
    article.className = `ssh-maintenance-run ${run.status}`;
    const heading = document.createElement('div');
    heading.className = 'ssh-maintenance-run-heading';
    const alias = document.createElement('strong');
    alias.textContent = run.alias;
    const status = document.createElement('span');
    status.textContent = run.status.toUpperCase();
    heading.append(alias, status);
    const date = document.createElement('small');
    date.textContent = new Date(run.created_at).toLocaleString('id-ID');
    article.append(heading, date);
    if (run.output) {
      const output = document.createElement('pre');
      output.textContent = run.output;
      article.appendChild(output);
    }
    container.appendChild(article);
  });
}

// ════════════════════════════════════
// BACKGROUND
// ════════════════════════════════════
function togglePanel(id) {
  ['model-panel','bg-panel'].forEach(p => { if(p!==id) document.getElementById(p).classList.remove('open'); });
  document.getElementById(id).classList.toggle('open');
}

document.addEventListener('click', e => {
  if (!e.target.closest('.float-panel') && !e.target.closest('.tool-btn') && !e.target.closest('#docker-panel') && e.target.id !== 'docker-toggle') {
    document.querySelectorAll('.float-panel').forEach(p => p.classList.remove('open'));
  }
});

function setBg(name, el) {
  setBodyBackgroundClass(`bg-${name}`);
  document.body.style.backgroundColor = '';
  document.body.style.background = '';
  document.body.style.backgroundImage = '';
  document.querySelectorAll('.bg-preset').forEach(b => b.classList.remove('active'));
  if (el) el.classList.add('active');
  localStorage.setItem('sk_bg', JSON.stringify({ type: 'preset', value: name }));
}

function setBgColor(color) {
  setBodyBackgroundClass('bg-color-custom');
  document.body.style.setProperty('--user-bg-color', color);
  document.body.style.background = '';
  document.body.style.backgroundImage = '';
  document.querySelectorAll('.bg-preset').forEach(b => b.classList.remove('active'));
  localStorage.setItem('sk_bg', JSON.stringify({ type: 'color', value: color }));
}

function setBgImage() {
  const url = document.getElementById('bg-url').value.trim();
  if (!url) return;
  setBodyBackgroundClass('bg-custom');
  document.body.style.backgroundColor = '';
  document.body.style.backgroundImage = `url(${url})`;
  document.querySelectorAll('.bg-preset').forEach(b => b.classList.remove('active'));
  localStorage.setItem('sk_bg', JSON.stringify({ type: 'image', value: url }));
}

function loadSavedBg() {
  const saved = localStorage.getItem('sk_bg');
  if (!saved) return;
  try {
    const { type, value } = JSON.parse(saved);
    if (type === 'preset') {
      setBodyBackgroundClass(`bg-${value}`);
      document.body.style.background = '';
      document.body.style.backgroundImage = '';
      document.querySelector(`.bg-preset[data-bg="${value}"]`)?.classList.add('active');
    } else if (type === 'color') {
      setBodyBackgroundClass('bg-color-custom');
      document.body.style.background = '';
      document.body.style.setProperty('--user-bg-color', value);
      document.getElementById('bg-color').value = value;
    } else if (type === 'image') {
      setBodyBackgroundClass('bg-custom');
      document.body.style.backgroundColor = '';
      document.body.style.backgroundImage = `url(${value})`;
      document.getElementById('bg-url').value = value;
    }
  } catch {}
}

function setBodyBackgroundClass(backgroundClass) {
  document.body.classList.remove('bg-dark', 'bg-ocean', 'bg-night', 'bg-forest', 'bg-custom');
  document.body.classList.remove('bg-color-custom');
  if (backgroundClass) document.body.classList.add(backgroundClass);
}

// ════════════════════════════════════
// THEME
// ════════════════════════════════════
function applyTheme() {
  document.body.classList.toggle('light', isLight);
  document.getElementById('theme-btn').innerHTML = uiIcon(isLight ? 'sun' : 'moon');
  document.getElementById('login-screen').style.background = isLight ? '#f0f5fa' : '#06090f';
}

function toggleTheme() {
  isLight = !isLight;
  localStorage.setItem('sk_theme', isLight ? 'light' : 'dark');
  applyTheme();
}

// ════════════════════════════════════
// LOCAL TIME ATMOSPHERE & 3D LIGHTING
// ════════════════════════════════════
const DAYLIGHT_PRESETS = [
  {
    start: 5, end: 8, phase: 'Pagi',
    lighting: { hemisphereSky: '#ffe3c4', hemisphereGround: '#3b2830', hemisphereIntensity: 0.78, keyColor: '#ffd0a0', keyIntensity: 2, keyPosition: [-4, 2, 5], fillColor: '#a7c9f5', fillIntensity: 0.42, fillPosition: [4, 2, 1], rimColor: '#ffd5aa', rimIntensity: 0.5, rimPosition: [0, 3, -5], exposure: 0.9 },
  },
  {
    start: 8, end: 16, phase: 'Siang',
    lighting: { hemisphereSky: '#e5f3ff', hemisphereGround: '#253040', hemisphereIntensity: 0.9, keyColor: '#fff1d6', keyIntensity: 2.15, keyPosition: [-2, 6, 4], fillColor: '#9ac8ff', fillIntensity: 0.45, fillPosition: [4, 2, 1], rimColor: '#d0e6ff', rimIntensity: 0.34, rimPosition: [0, 3, -5], exposure: 0.94 },
  },
  {
    start: 16, end: 19, phase: 'Senja',
    lighting: { hemisphereSky: '#ffc79e', hemisphereGround: '#39222d', hemisphereIntensity: 0.68, keyColor: '#ffad79', keyIntensity: 1.9, keyPosition: [4, 1.6, 4], fillColor: '#8faadd', fillIntensity: 0.38, fillPosition: [-4, 2, 1], rimColor: '#ffb88a', rimIntensity: 0.62, rimPosition: [0, 3, -5], exposure: 0.82 },
  },
  {
    start: 19, end: 29, phase: 'Malam',
    lighting: { hemisphereSky: '#9bb7ed', hemisphereGround: '#111522', hemisphereIntensity: 0.42, keyColor: '#d5e2ff', keyIntensity: 1.2, keyPosition: [-3, 5, -4], fillColor: '#789be8', fillIntensity: 0.55, fillPosition: [4, 1, 2], rimColor: '#a8baff', rimIntensity: 0.7, rimPosition: [0, 3, -5], exposure: 0.72 },
  },
];

function getDaylightPreset(date = new Date()) {
  const hour = date.getHours() + date.getMinutes() / 60;
  return DAYLIGHT_PRESETS.find(preset => hour >= preset.start && hour < preset.end)
    || DAYLIGHT_PRESETS[DAYLIGHT_PRESETS.length - 1];
}

function updateDaylight() {
  const preset = getDaylightPreset();
  const toggle = document.getElementById('daylight-toggle');
  const status = document.getElementById('daylight-status');
  if (toggle) toggle.checked = daylightEnabled;
  if (status) status.textContent = daylightEnabled
    ? `${preset.phase} · ${new Intl.DateTimeFormat('id-ID', { hour: '2-digit', minute: '2-digit' }).format(new Date())}`
    : 'Pencahayaan otomatis mati';
  if (model) model.setLighting(daylightEnabled ? preset.lighting : DAYLIGHT_PRESETS[1].lighting);
}

function initDaylight() {
  updateDaylight();
  if (daylightTimer) clearInterval(daylightTimer);
  daylightTimer = setInterval(updateDaylight, 60_000);
}

function toggleDaylight(enabled) {
  daylightEnabled = enabled;
  localStorage.setItem('sk_auto_daylight', String(enabled));
  updateDaylight();
}

// ════════════════════════════════════
// MODEL SETTINGS
// ════════════════════════════════════
function isMobile() { return window.innerWidth <= 768; }
function getCanvasSize() {
  return isMobile()
    ? { W: window.innerWidth, H: window.innerHeight * 0.35 }
    : { W: window.innerWidth - 400, H: window.innerHeight };
}

function updateModel(key, val) {
  if (!model) return;
  if (key === 'scale') modelSettings.scale = parseFloat(val);
  else if (key === 'x') modelSettings.offsetX = parseFloat(val);
  else if (key === 'y') modelSettings.offsetY = parseFloat(val);
  applyModelTransform();
  localStorage.setItem('sk_model', JSON.stringify(modelSettings));
}

function applyModelTransform() {
  // Reposisi bubble setelah transform diterapkan
  requestAnimationFrame(() => {
    const skMsg = document.getElementById('sk-speech');
    if (skMsg && parseFloat(skMsg.style.opacity) > 0) positionBubble();
  });
  if (!model) return;
  model.setSettings(modelSettings);
}

function resetModel() {
  modelSettings = { ...DEFAULT_MODEL };
  localStorage.setItem('sk_model', JSON.stringify(modelSettings));
  localStorage.setItem('sk_model_version', '3');
  document.getElementById('s-scale').value = DEFAULT_MODEL.scale;
  document.getElementById('s-x').value     = DEFAULT_MODEL.offsetX;
  document.getElementById('s-y').value     = DEFAULT_MODEL.offsetY;
  document.getElementById('v-scale').textContent = DEFAULT_MODEL.scale + '%';
  document.getElementById('v-x').textContent     = DEFAULT_MODEL.offsetX;
  document.getElementById('v-y').textContent     = DEFAULT_MODEL.offsetY;
  applyModelTransform();
}

function loadSavedSettings() {
  document.getElementById('s-scale').value = modelSettings.scale;
  document.getElementById('s-x').value     = modelSettings.offsetX;
  document.getElementById('s-y').value     = modelSettings.offsetY;
  document.getElementById('v-scale').textContent = modelSettings.scale + '%';
  document.getElementById('v-x').textContent     = modelSettings.offsetX;
  document.getElementById('v-y').textContent     = modelSettings.offsetY;
}

// ════════════════════════════════════
// PMX / MMD
// ════════════════════════════════════
async function initMMD3D() {
  const canvas = document.getElementById('cv');
  const status = document.getElementById('model-status');
  if (model) {
    model.dispose();
    model = null;
  }
  if (status) {
    status.hidden = false;
    status.textContent = 'Memuat model PMX...';
  }
  try {
    const createShorekeeper3D = await window.loadShorekeeper3D();
    if (typeof createShorekeeper3D !== 'function') {
      throw new Error('Modul model 3D belum dimuat.');
    }
    model = await createShorekeeper3D(canvas, modelSettings, message => {
      if (status) {
        status.textContent = message;
        status.hidden = !message;
      }
    });
    loadSavedSettings();
    applyModelTransform();
    updateDaylight();
    model.motion('Idle');
    if (!canvas.dataset.modelClickBound) {
      canvas.addEventListener('click', event => {
        if (!model || model.isDragging || event.target !== canvas) return;
        const rect = canvas.getBoundingClientRect();
        const x = (event.clientX - rect.left) / rect.width;
        const y = (event.clientY - rect.top) / rect.height;
        const headY = 0.18;
        const dist = Math.sqrt((x - 0.5) ** 2 + (y - headY) ** 2);
        if (dist < 0.18) handleHeadClick();
        else if (y > headY && y < 0.68) handleBodyClick();
        else handleAreaClick();
      });
      canvas.dataset.modelClickBound = 'true';
    }
  } catch (err) {
    const message = `Model 3D gagal dimuat: ${err.message || err}`;
    console.error(message, err);
    if (status) {
      status.textContent = message;
      status.hidden = false;
    }
  }
}

function triggerExp(name) {
  if (!model) return;
  model.expression(name);
  model.react(name);
}

function autoExpression(text) {
  const t = text.toLowerCase();
  if (/down|offline|tidak aktif|tidak tersedia/.test(t))                triggerExp('crying');
  else if (/critical|kritis|overload|melewati ambang/.test(t))           triggerExp('angry');
  else if (/gagal|error|anomali|masalah|rusak/.test(t))                  triggerExp('surprised');
  else if (/maaf|aduh|khawatir|perlu perhatian/.test(t))                 triggerExp('confused');
  else if (/tidak yakin|mungkin|belum pasti/.test(t))                    triggerExp('confused');
  else if (/berhasil|aman|stabil|aktif|normal|lancar/.test(t))           triggerExp('heart');
  else if (/waspada|peringatan|alert|threshold/.test(t))                 triggerExp('surprised');
  else if (/laporan|status|data|cpu|ram/.test(t))                        triggerExp('star');
  setTimeout(() => { if (model) model.expression(''); }, 4000);
}

// ════════════════════════════════════
// TTS
// ════════════════════════════════════
function toggleTTS() {
  autoTTS = !autoTTS;
  localStorage.setItem('sk_tts', autoTTS);
  const btn = document.getElementById('tts-toggle');
  btn.innerHTML = uiIcon(autoTTS ? 'volume' : 'volume-off');
  btn.title = autoTTS ? 'Audio aktif' : 'Audio mati';
  btn.classList.toggle('on', autoTTS);
  if (!autoTTS) {
    synth.cancel();
    ttsSpeaking = false;
    if (model) model.motion('Idle');
  }
}

function getBestVoice() {
  const voices = synth.getVoices();
  const preferred = ['Microsoft Hazel', 'Microsoft Susan', 'Hazel', 'Susan'];
  for (const name of preferred) {
    const v = voices.find(v => v.name.includes(name));
    if (v) return v;
  }
  return voices.find(v => !/male|man|george|david|mark/i.test(v.name)) || voices[0];
}

function playTTS(msgId, btn) {
  if (ttsSpeaking) {
    synth.cancel(); ttsSpeaking = false;
    if (model) model.motion('Idle');
    document.querySelectorAll('.tts-btn').forEach(b => { b.classList.remove('playing'); b.innerHTML = `${uiIcon('volume')} Dengar`; });
    if (btn.dataset.stopped === msgId) { btn.dataset.stopped = ''; return; }
  }
  btn.dataset.stopped = msgId;
  btn.classList.add('playing');
  btn.innerHTML = `${uiIcon('stop')} Stop`;
  ttsSpeaking = true;

  const cleanText = (btn.dataset.text || '')
    .replace(/\*\*(.+?)\*\*/g, '$1').replace(/`([^`]+)`/g, '$1')
    .replace(/[├└│]/g, '').trim();

  ttsUtter = new SpeechSynthesisUtterance(cleanText);
  ttsUtter.rate = 0.95; ttsUtter.pitch = 1.1; ttsUtter.volume = 1.0;

  const setVoice = () => {
    const voice = getBestVoice();
    if (voice) ttsUtter.voice = voice;
    if (model) model.motion('Talk', Math.min(120_000, Math.max(5000, cleanText.length * 70)));
    ttsUtter.onend = () => { ttsSpeaking = false; btn.classList.remove('playing'); btn.innerHTML = `${uiIcon('volume')} Dengar`; if(model) model.motion('Idle'); };
    ttsUtter.onerror = () => { ttsSpeaking = false; btn.classList.remove('playing'); btn.innerHTML = `${uiIcon('volume')} Dengar`; if(model) model.motion('Idle'); };
    synth.speak(ttsUtter);
  };

  synth.getVoices().length > 0 ? setVoice() : (synth.onvoiceschanged = setVoice);
}

// ════════════════════════════════════
// VOICE INPUT
// ════════════════════════════════════
function initVoice() {
  const SpeechRec = window.SpeechRecognition || window.webkitSpeechRecognition;
  if (!SpeechRec) { document.getElementById('mic-btn').style.display = 'none'; return; }
  recognition = new SpeechRec();
  recognition.continuous = false; recognition.interimResults = true; recognition.lang = 'id-ID';
  recognition.onresult = e => { inp.value = Array.from(e.results).map(r => r[0].transcript).join(''); inp.style.height = 'auto'; inp.style.height = Math.min(inp.scrollHeight,110)+'px'; };
  recognition.onend = () => { isRecording = false; document.getElementById('mic-btn').classList.remove('recording'); document.getElementById('mic-btn').innerHTML = uiIcon('mic'); if (inp.value.trim()) send(); };
  recognition.onerror = () => { isRecording = false; document.getElementById('mic-btn').classList.remove('recording'); document.getElementById('mic-btn').innerHTML = uiIcon('mic'); };
}

function toggleVoice() {
  if (!recognition) return;
  if (isRecording) { recognition.stop(); return; }
  if (ttsSpeaking) {
    synth.cancel();
    ttsSpeaking = false;
    if (model) model.motion('Idle');
  }
  isRecording = true;
  document.getElementById('mic-btn').classList.add('recording');
  document.getElementById('mic-btn').innerHTML = uiIcon('stop');
  recognition.lang = 'id-ID';
  recognition.start();
}

// ════════════════════════════════════
// INIT
// ════════════════════════════════════
// ════════════════════════════════════
// 3D MODEL CLICK REACTIONS
// ════════════════════════════════════

const clickResponses = {
    head: [
        { expr: 'confused',  motion: 'curious',   msg: 'Ada yang perlu saya periksa, Kak?' },
        { expr: 'heart',     motion: 'reassure',  msg: 'Saya di sini. Apa yang sedang Anda butuhkan?' },
        { expr: 'surprised', motion: 'surprised', msg: 'Saya mendengarkan, Kak.' },
    ],
    body: [
        { expr: 'heart',     motion: 'reassure', msg: 'Semua dalam pengawasan. Saya siap membantu.' },
        { expr: 'confused',  motion: 'curious',  msg: 'Apa ada layanan yang ingin diperiksa?' },
        { expr: 'heart',     motion: 'reassure', msg: 'Saya akan tetap menjaga sistem tetap stabil.' },
    ],
    area: [
        { expr: 'surprised', motion: 'surprised', msg: 'Ada perubahan?' },
        { expr: 'confused',  motion: 'curious',   msg: 'Saya sedang menyimak.' },
        { expr: 'heart',     motion: 'reassure',  msg: 'Silakan, saya siap membantu.' },
    ],
};

let lastClickTime = 0;
const CLICK_COOLDOWN = 2000;

function handleHeadClick() {
    const now = Date.now();
    if (now - lastClickTime < CLICK_COOLDOWN) return;
    lastClickTime = now;

    const r = clickResponses.head[Math.floor(Math.random() * clickResponses.head.length)];
    triggerExp(r.expr);
    if (model) {
        model.motion(r.motion);
    }

    // Tampilkan pesan bubble singkat
    showClickBubble(r.msg);
}

function handleBodyClick() {
    const now = Date.now();
    if (now - lastClickTime < CLICK_COOLDOWN) return;
    lastClickTime = now;

    const r = clickResponses.body[Math.floor(Math.random() * clickResponses.body.length)];
    triggerExp(r.expr);
    if (model) {
        model.motion(r.motion);
    }
    showClickBubble(r.msg);
}

function handleAreaClick() {
    const now = Date.now();
    if (now - lastClickTime < CLICK_COOLDOWN) return;
    lastClickTime = now;

    const r = clickResponses.area[Math.floor(Math.random() * clickResponses.area.length)];
    triggerExp(r.expr);
    showClickBubble(r.msg);
}

let bubbleTimeout = null;

// Hitung posisi kepala model di layar berdasarkan canvas + model settings
function getHeadScreenPos() {
  const canvas = document.getElementById('cv');
  if (!canvas) return null;
  const rect = canvas.getBoundingClientRect();

  const s       = modelSettings || DEFAULT_MODEL;
  const scale   = (s.scale || DEFAULT_MODEL.scale) / 100;
  const offsetX = parseFloat(s.offsetX) || 0;
  const offsetY = parseFloat(s.offsetY) || 0;

  // Model 3D berdiri dari bawah canvas.
  // Kepala ada di ~15% dari atas canvas pada scale 100%.
  // Scale < 100 → model lebih kecil → kepala lebih turun proporsional.
  // offsetY positif = model naik → kepala ikut naik.

  const mob = isMobile();

  // Titik acuan: pusat bawah canvas (pivot model)
  const pivotX = rect.left + rect.width  / 2 + offsetX;
  const pivotY = rect.top  + rect.height       + offsetY;

  // Tinggi model visual = canvas.height * scale
  // Kepala ada di ~85% dari atas model (dari bawah pivot)
  const modelH = rect.height * (2.15 / 2.8) * scale;
  const headFromBottom = modelH * 0.9;

  const headX = pivotX;
  const headY = pivotY - headFromBottom;

  return { x: headX, y: headY };
}

function positionBubble() {
  const skMsg = document.getElementById('sk-speech');
  if (!skMsg) return;

  const pos = getHeadScreenPos();
  if (!pos) return;

  const bubbleW   = skMsg.offsetWidth  || 280;
  const bubbleH   = skMsg.offsetHeight || 60;
  const margin    = 16;
  const isMob     = isMobile();

  if (isMob) {
    // Mobile: tepat di atas kepala, tengah secara X
    let left = pos.x - bubbleW / 2;
    let top  = pos.y - bubbleH - margin;
    left = Math.max(8, Math.min(window.innerWidth - bubbleW - 8, left));
    top  = Math.max(8, top);
    skMsg.style.left      = left + 'px';
    skMsg.style.top       = top  + 'px';
    skMsg.style.transform = 'none';
  } else {
    // Desktop: tampil di kanan-atas kepala
    // Model ada di kiri layar (canvas width = innerWidth - 400)
    // Ruang aman: x = 0 s/d (innerWidth - 400 - margin)
    const panelLeft = window.innerWidth - 400;
    let left = pos.x + margin * 3;          // geser kanan dari kepala
    let top  = pos.y - bubbleH - margin;    // di atas kepala

    // Kalau tidak muat di kanan, taruh di kiri kepala
    if (left + bubbleW > panelLeft - margin) {
      left = pos.x - bubbleW - margin * 3;
    }
    left = Math.max(margin, left);
    top  = Math.max(margin, top);
    skMsg.style.left      = left + 'px';
    skMsg.style.top       = top  + 'px';
    skMsg.style.transform = 'none';
  }
}

function showClickBubble(text) {
  const skMsg = document.getElementById('sk-speech');
  if (!skMsg) return;
  skMsg.textContent = text;
  // Posisikan dulu (sementara invisible agar bisa ukur offsetWidth)
  skMsg.style.visibility = 'hidden';
  skMsg.style.opacity    = '1';
  // Tunggu 1 frame agar browser render ukuran teks dulu
  requestAnimationFrame(() => {
    positionBubble();
    skMsg.style.visibility = 'visible';
    if (bubbleTimeout) clearTimeout(bubbleTimeout);
    bubbleTimeout = setTimeout(() => { skMsg.style.opacity = '0'; }, 3500);
  });
}

// ════════════════════════════════════
// MOOD SYSTEM
// ════════════════════════════════════
let currentMood = 'tenang';

function applyMood(mood, expression, label) {
  if (!mood || mood === currentMood) return;
  currentMood = mood;

  // Update the model expression
  if (expression) triggerExp(expression);

  // Update mood indicator di header
  const ico = document.querySelector('#ph .ico');
  if (ico) ico.textContent = label || moodLabel(mood);

  // Update tooltip
  const btn = document.querySelector('#ph .ico');
  if (btn) btn.title = `Mood SK: ${mood}`;

  // Log
  console.log(`Mood SK: ${mood}`);
}

function moodLabel(mood) {
  return ({
    tenang: 'TENANG',
    khawatir: 'PEDULI',
    siaga: 'SIAGA',
    frustrasi: 'FOKUS',
    santai: 'SANTAI',
    hangat: 'HANGAT',
  })[mood] || 'SK';
}

async function loadMood() {
  if (userRole !== 'admin') return;
  try {
    const r = await fetch('/api/mood');
    const d = await r.json();
    if (d.ok) applyMood(d.mood, d.expression, d.label);
  } catch {}
}

// ════════════════════════════════════
// UPTIME HISTORY
// ════════════════════════════════════
function toggleUptimePanel() {
  if (userRole !== 'admin') return;
  const panel = document.getElementById('uptime-panel');
  if (!panel) return;
  const isOpen = panel.classList.contains('open');
  setWorkspacePanel('uptime-panel', !isOpen);
  if (isOpen) {
    arrangeMonitorPanels();
  } else {
    lastMonitorPanelOpened = 'uptime';
    loadUptimeData(getSelectedUptimeDays());
    if (uptimeRefreshTimer) clearInterval(uptimeRefreshTimer);
    uptimeRefreshTimer = setInterval(() => {
      if (panel.classList.contains('open') && !document.querySelector('.uptime-detail-header')) {
        loadUptimeData(getSelectedUptimeDays());
      }
    }, 30_000);
  }
  arrangeMonitorPanels();
}

function getSelectedUptimeDays() {
  return parseInt(document.querySelector('.uptime-day-btn.active')?.dataset.days || '7');
}

// Agar showUptimePanel lama tetap bekerja kalau ada yang memanggil
function showUptimePanel(days) { toggleUptimePanel(); }

async function loadUptimeData(days = 7) {
  const body = document.getElementById('uptime-body');
  if (!body) return;
  body.innerHTML = '<div style="color:var(--text-muted);font-size:12px;padding:16px;text-align:center">Memuat data uptime...</div>';
  try {
    const r = await fetch(`/api/uptime?days=${days}`);
    const d = await r.json();
    if (!d.ok) { body.innerHTML = '<div style="color:var(--text-muted);font-size:12px;padding:16px">Gagal memuat data.</div>'; return; }
    if (!d.summary?.length) { body.innerHTML = '<div style="color:var(--text-muted);font-size:12px;padding:16px;text-align:center">Belum ada data uptime.</div>'; return; }

    body.innerHTML = d.summary.map(s => {
      const pct   = parseFloat(s.uptimePct) || 0;
      const status = s.isOnline === true ? 'online' : s.isOnline === false ? 'offline' : 'unknown';
      const statusLabel = status === 'online' ? 'ONLINE' : status === 'offline' ? 'OFFLINE' : 'UNKNOWN';
      const uptimeColor = pct >= 99 ? '#3aaa70' : pct >= 95 ? '#d4aa20' : '#e05555';
      const color = status === 'offline' ? '#e05555' : status === 'unknown' ? 'var(--text-muted)' : uptimeColor;
      const bar = Math.min(100, Math.round(pct));
      const lastDownStr = s.lastDown ? new Date(s.lastDown).toLocaleString('id-ID') : null;
      const statusDetail = lastDownStr
        ? `Terakhir down: ${lastDownStr}`
        : status === 'online'
          ? 'Belum ada downtime tercatat'
          : status === 'offline'
            ? 'Offline; event downtime belum tercatat'
            : 'Status terkini belum tersedia';
      return `
        <div class="uptime-item" data-uptime-alias="${escapeHtml(s.alias)}" data-uptime-days="${Number(days)}">
          <div class="uptime-item-header">
            <span class="uptime-status ${status}" aria-label="${statusLabel}"></span>
            <span class="uptime-alias">${escapeHtml(s.alias)}</span>
            <span class="uptime-status-label ${status}">${statusLabel}</span>
            <span class="uptime-pct" style="color:${color}">${pct.toFixed(1)}%</span>
          </div>
          <div class="uptime-bar-wrap">
            <div class="uptime-bar" style="width:${bar}%;background:${color}"></div>
          </div>
          <div class="uptime-lastdown">${statusDetail}</div>
        </div>`;
    }).join('');
    body.querySelectorAll('[data-uptime-alias]').forEach(item => {
      item.addEventListener('click', () => loadUptimeDetail(item.dataset.uptimeAlias, Number(item.dataset.uptimeDays)));
    });
  } catch {
    body.innerHTML = '<div style="color:var(--text-muted);font-size:12px;padding:16px">Error memuat data.</div>';
  }
}

async function loadUptimeDetail(alias, days = 7) {
  const body = document.getElementById('uptime-body');
  if (!body) return;
  body.innerHTML = '<div style="color:var(--text-muted);font-size:12px;padding:16px;text-align:center">Memuat detail...</div>';
  try {
    const r = await fetch(`/api/uptime/${encodeURIComponent(alias)}?days=${days}`);
    const d = await r.json();
    if (!d.ok) return;
    const pct   = parseFloat(d.uptimePct) || 0;
    const color = pct >= 99 ? '#3aaa70' : pct >= 95 ? '#d4aa20' : '#e05555';
    const bar   = Math.min(100, Math.round(pct));
    const evHtml = d.events?.length
      ? d.events.map(e => `
          <div class="uptime-event ${escapeHtml(e.status)}">
            <span><span class="status-dot ${escapeHtml(e.status)}"></span>${escapeHtml(e.status.toUpperCase())}</span>
            <span style="color:var(--text-muted)">${new Date(e.occurred_at).toLocaleString('id-ID')}</span>
          </div>`).join('')
      : '<div style="color:var(--text-muted);font-size:12px;padding:8px">Tidak ada event down.</div>';

    body.innerHTML = `
      <button onclick="loadUptimeData(${days})" class="uptime-back-btn">${uiIcon('back')} Semua Server</button>
      <div class="uptime-detail-header">
        <span style="font-weight:500">${escapeHtml(alias)}</span>
        <span style="color:${color};font-weight:600">${pct.toFixed(2)}%</span>
      </div>
      <div class="uptime-bar-wrap" style="margin:8px 0 16px">
        <div class="uptime-bar" style="width:${bar}%;background:${color}"></div>
      </div>
      <div style="font-size:10px;color:var(--text-muted);letter-spacing:1px;text-transform:uppercase;margin-bottom:8px">Riwayat Event (${days} hari)</div>
      <div class="uptime-events">${evHtml}</div>`;
  } catch {}
}

function setUptimeDays(days, btn) {
  document.querySelectorAll('.uptime-day-btn').forEach(b => b.classList.remove('active'));
  btn.classList.add('active');
  loadUptimeData(days);
}

// ════════════════════════════════════
// PING & WEB MONITOR DASHBOARD
// ════════════════════════════════════
function togglePingDashboard(filter = 'all', button) {
  if (userRole !== 'admin') return;
  const panel = document.getElementById('ping-dashboard-panel');
  if (!panel) return;
  pingDashboardFilter = ['host', 'http'].includes(filter) ? filter : 'all';
  const opening = !panel.classList.contains('open');
  setWorkspacePanel('ping-dashboard-panel', opening || Boolean(button));
  if (panel.classList.contains('open')) {
    lastMonitorPanelOpened = 'ping';
    document.querySelectorAll('.qa-btn').forEach(item => item.classList.remove('active'));
    if (button) button.classList.add('active');
    const title = document.getElementById('ping-dashboard-title');
    if (title) title.textContent = pingDashboardFilter === 'http'
      ? 'Web Monitor'
      : pingDashboardFilter === 'host' ? 'Monitoring Host' : 'Ping & Web Monitor';
    loadPingDashboard();
    pingDashboardTimer = setInterval(() => loadPingDashboard(undefined, true), 60_000);
  }
  arrangeMonitorPanels();
}

function arrangeMonitorPanels() {
  const pingPanel = document.getElementById('ping-dashboard-panel');
  const uptimePanel = document.getElementById('uptime-panel');
  pingPanel?.classList.remove('side-by-side', 'left-of-panel');
  uptimePanel?.classList.remove('side-by-side', 'left-of-panel');
}

function togglePingTargetForm(forceOpen, targetType) {
  const form = document.getElementById('ping-target-form');
  const type = document.getElementById('ping-target-type');
  if (!form || !type) return;
  const opening = forceOpen ?? form.hidden;
  form.hidden = !opening;
  if (!opening) return;
  type.value = targetType || (pingDashboardFilter === 'http' ? 'http' : 'ip');
  updatePingTargetFormType(type.value);
  document.getElementById('ping-target-name').focus();
}

function updatePingTargetFormType(type) {
  pingDashboardFilter = type === 'http' ? 'http' : 'host';
  const address = document.getElementById('ping-target-address');
  address.placeholder = type === 'http'
    ? 'URL, contoh: https://domain.example'
    : 'Host/IP, contoh: server.example atau 192.168.1.1';
  document.getElementById('ping-target-form-title').textContent = type === 'http'
    ? 'Tambah Web Monitor'
    : 'Tambah Host Monitor';
  document.getElementById('ping-dashboard-title').textContent = type === 'http' ? 'Web Monitor' : 'Monitoring Host';
  if (document.getElementById('ping-dashboard-panel')?.classList.contains('open')) loadPingDashboard();
}

async function submitPingTarget(event) {
  event.preventDefault();
  const form = document.getElementById('ping-target-form');
  const submit = form.querySelector('[type="submit"]');
  const name = document.getElementById('ping-target-name').value.trim();
  const target = document.getElementById('ping-target-address').value.trim();
  const type = document.getElementById('ping-target-type').value;
  submit.disabled = true;
  try {
    const response = await fetch('/api/monitoring/ping', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ name, target, type }),
    });
    const data = await response.json();
    if (!response.ok || !data.ok) throw new Error(data.message || 'Gagal menambahkan target.');
    form.reset();
    form.hidden = true;
    await loadPingDashboard();
  } catch (error) {
    window.alert(error.message || 'Gagal menambahkan target.');
  } finally {
    submit.disabled = false;
  }
}

async function editPingTarget(id, currentName, currentTarget) {
  const name = window.prompt('Nama monitor:', currentName);
  if (name === null) return;
  const target = window.prompt('Host atau URL:', currentTarget);
  if (target === null) return;
  try {
    const response = await fetch(`/api/monitoring/ping/${id}`, {
      method: 'PUT',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ name: name.trim(), target: target.trim() }),
    });
    const data = await response.json();
    if (!response.ok || !data.ok) throw new Error(data.message || 'Gagal memperbarui target.');
    await loadPingDashboard();
  } catch (error) {
    window.alert(error.message || 'Gagal memperbarui target.');
  }
}

async function deletePingTarget(id, name) {
  if (!window.confirm(`Hapus monitor "${name}"?`)) return;
  try {
    const response = await fetch(`/api/monitoring/ping/${id}`, {
      method: 'DELETE',
    });
    const data = await response.json();
    if (!response.ok || !data.ok) throw new Error(data.message || 'Gagal menghapus target.');
    await loadPingDashboard();
  } catch (error) {
    window.alert(error.message || 'Gagal menghapus target.');
  }
}

async function loadPingDashboard(hours, silent = false) {
  const body = document.getElementById('ping-dashboard-body');
  const summary = document.getElementById('ping-dashboard-summary');
  const range = document.getElementById('ping-dashboard-range');
  if (!body || !summary || !range) return;
  if (hours !== undefined) range.value = String(hours);
  const requestId = ++pingDashboardRequest;
  body.querySelector('.ping-dashboard-warning')?.remove();
  if (!silent) body.innerHTML = '<div class="ping-dashboard-empty">Memuat data monitor...</div>';
  try {
    const response = await fetch(`/api/monitoring/ping?hours=${range.value}`);
    const data = await response.json();
    if (requestId !== pingDashboardRequest) return;
    if (!response.ok || !data.ok) throw new Error(data.message || 'Gagal memuat data monitor.');
    renderPingDashboard(data.targets || [], data.hours);
  } catch (error) {
    if (requestId !== pingDashboardRequest) return;
    if (!silent) {
      summary.innerHTML = '';
      body.innerHTML = `<div class="ping-dashboard-empty error">${escapeHtml(error.message || 'Gagal memuat data monitor.')}</div>`;
    } else {
      const warning = document.createElement('div');
      warning.className = 'ping-dashboard-warning';
      warning.textContent = `Pembaruan gagal: ${error.message || 'periksa koneksi ke server.'}`;
      body.prepend(warning);
    }
  }
}

function renderPingDashboard(targets, hours) {
  const body = document.getElementById('ping-dashboard-body');
  const summary = document.getElementById('ping-dashboard-summary');
  if (!body || !summary) return;
  const visibleTargets = targets.filter(target => pingDashboardFilter === 'all'
    || (pingDashboardFilter === 'http' ? target.type === 'http' : target.type !== 'http'));

  const online = visibleTargets.filter(target => target.isUp === true).length;
  const offline = visibleTargets.filter(target => target.isUp === false).length;
  const unknown = visibleTargets.length - online - offline;
  summary.innerHTML = `
    <div class="ping-summary-item"><strong>${visibleTargets.length}</strong><span>${pingDashboardFilter === 'http' ? 'Web' : 'Target'}</span></div>
    <div class="ping-summary-item online"><strong>${online}</strong><span>Online</span></div>
    <div class="ping-summary-item offline"><strong>${offline}</strong><span>Down</span></div>
    <div class="ping-summary-item"><strong>${unknown}</strong><span>Belum ada data</span></div>`;

  if (!visibleTargets.length) {
    const targetType = pingDashboardFilter === 'http' ? 'URL web' : 'host monitoring';
    body.innerHTML = `<div class="ping-dashboard-empty">Belum ada ${targetType} aktif. Tambahkan target melalui menu Ping Monitor di Telegram.</div>`;
    return;
  }

  body.innerHTML = visibleTargets.map(target => {
    const status = target.isUp === true ? 'online' : target.isUp === false ? 'offline' : 'unknown';
    const statusLabel = target.isUp === true ? 'ONLINE' : target.isUp === false ? 'DOWN' : 'MENUNGGU DATA';
    const uptime = Number.isFinite(target.uptimePercent) ? `${target.uptimePercent.toFixed(2)}%` : '—';
    const periodLabel = hours >= 24 ? `${hours / 24} hari` : `${hours} jam`;
    const latency = Number.isFinite(target.latencyMs) ? `${target.latencyMs} ms` : '—';
    const average = Number.isFinite(target.averageLatencyMs) ? `${target.averageLatencyMs} ms` : '—';
    const chartPoints = target.samples || [];
    const maxLatency = Math.max(1, ...chartPoints.map(sample => sample.latencyMs || 0));
    const points = chartPoints.map((sample, index) => {
      const x = chartPoints.length < 2 ? 160 : 6 + (index / (chartPoints.length - 1)) * 308;
      const y = 62 - ((sample.latencyMs || 0) / maxLatency) * 54;
      return `${x.toFixed(1)},${y.toFixed(1)}`;
    }).join(' ');
    const timelinePoints = chartPoints.length <= 84
      ? chartPoints
      : Array.from({ length: 84 }, (_, index) => chartPoints[Math.round(index * (chartPoints.length - 1) / 83)]);
    const timeline = timelinePoints.map(sample =>
      `<span class="ping-timeline-point ${sample.isUp ? 'up' : 'down'}" title="${escapeHtml(new Date(sample.checkedAt).toLocaleString('id-ID'))}: ${sample.isUp ? `${sample.latencyMs ?? '—'} ms` : 'Down'}"></span>`
    ).join('');
    const lastChecked = target.lastChecked
      ? `Pemeriksaan terakhir ${escapeHtml(new Date(target.lastChecked).toLocaleString('id-ID'))}`
      : 'Belum pernah diperiksa';

    return `
      <article class="ping-monitor-card">
        <div class="ping-monitor-card-header">
          <div class="ping-monitor-title">
            <span class="ping-status-dot ${status}"></span>
            <div><h4>${escapeHtml(target.name)}</h4><span>${target.type === 'http' ? 'WEB' : 'TCP HOST'} · ${escapeHtml(target.target)}</span></div>
          </div>
          <span class="ping-status-label ${status}">${statusLabel}</span>
        </div>
        <div class="ping-monitor-metrics">
          <div><span>Uptime ${periodLabel}</span><strong>${uptime}</strong></div>
          <div><span>Latensi</span><strong>${latency}</strong></div>
          <div><span>Rata-rata</span><strong>${average}</strong></div>
        </div>
        <div class="ping-chart-label">Latensi (ms) · arahkan kursor ke grafik untuk detail</div>
        <div class="ping-chart-wrap">
          <svg class="ping-latency-chart" data-target-id="${target.id}" viewBox="0 0 320 72" role="img" aria-label="Grafik latensi ${escapeHtml(target.name)}">
            <path class="ping-chart-grid" d="M4 62H316 M4 35H316 M4 8H316"></path>
            ${points ? `<polyline class="ping-chart-line ${status}" points="${points}"></polyline>` : ''}
            ${!points ? '<text x="160" y="40" text-anchor="middle">Belum ada sampel</text>' : ''}
          </svg>
          <div class="ping-chart-tooltip" role="status" aria-live="polite" hidden></div>
        </div>
        <div class="ping-timeline" aria-label="Timeline ketersediaan">${timeline}</div>
        <div class="ping-monitor-foot">${lastChecked}</div>
        <div class="ping-monitor-actions">
          <button type="button" data-monitor-action="edit" data-target-id="${Number(target.id)}" data-target-name="${escapeHtml(target.name)}" data-target-value="${escapeHtml(target.target)}">${uiIcon('edit')} Edit</button>
          <button type="button" class="danger" data-monitor-action="delete" data-target-id="${Number(target.id)}" data-target-name="${escapeHtml(target.name)}">${uiIcon('trash')} Hapus</button>
        </div>
      </article>`;
  }).join('');

  body.querySelectorAll('[data-monitor-action]').forEach(button => {
    button.addEventListener('click', () => {
      const { monitorAction, targetId, targetName, targetValue } = button.dataset;
      if (monitorAction === 'edit') editPingTarget(Number(targetId), targetName, targetValue);
      if (monitorAction === 'delete') deletePingTarget(Number(targetId), targetName);
    });
  });

  body.querySelectorAll('.ping-latency-chart').forEach(chart => {
    const target = visibleTargets.find(item => String(item.id) === chart.dataset.targetId);
    const samples = target?.samples || [];
    const wrap = chart.parentElement;
    const tooltip = wrap?.querySelector('.ping-chart-tooltip');
    if (!samples.length || !wrap || !tooltip) return;

    chart.addEventListener('pointermove', event => {
      const bounds = chart.getBoundingClientRect();
      const position = Math.max(0, Math.min(1, (event.clientX - bounds.left) / bounds.width));
      const sample = samples[Math.round(position * (samples.length - 1))];
      const time = new Date(sample.checkedAt);
      const statusText = sample.isUp ? 'UP' : 'DOWN';
      const latencyText = sample.latencyMs === null ? 'Tidak tersedia' : `${sample.latencyMs} ms`;
      tooltip.textContent = `Ping: ${latencyText} · Status: ${statusText} · Waktu: ${time.toLocaleString('id-ID')}`;
      tooltip.hidden = false;
      tooltip.style.left = `${Math.min(Math.max(90, event.clientX - bounds.left), bounds.width - 90)}px`;
      tooltip.style.top = `${Math.max(0, event.clientY - bounds.top - 32)}px`;
    });
    chart.addEventListener('pointerleave', () => {
      tooltip.hidden = true;
    });
  });
}

// ════════════════════════════════════
// LOGOUT
// ════════════════════════════════════
async function logout() {
  if (!confirm('Yakin mau logout?')) return;
  setWorkspacePanel('', false);
  try {
    await fetch('/api/logout', {
      method:  'POST',
      
    });
  } catch {}
  isAuthenticated = false;
  userRole = 'guest';
  if (ws) { ws.close(); ws = null; }
  showLogin();
  // Reset form
  document.getElementById('un-input').value = '';
  document.getElementById('pw-input').value = '';
  document.getElementById('login-err').textContent = '';
}

applyTheme();
checkAuth();
updateSnmpFormVersion('v2c');

// ════════════════════════════════════
// SIDE PANEL (REMINDER & NOTES)
// ════════════════════════════════════
let currentTab = 'reminder';
let currentNoteTag = '';

function toggleSidePanel() {
  const panel = document.getElementById('side-panel');
  const opening = !panel.classList.contains('open');
  setWorkspacePanel('side-panel', opening);
  if (opening) {
    loadReminders();
    loadNotes();
    loadReportSchedule();
    // Set default datetime ke sekarang + 1 jam
    const dt = new Date(Date.now() + 3600000);
    const local = new Date(dt.getTime() - dt.getTimezoneOffset() * 60000)
      .toISOString().slice(0, 16);
    document.getElementById('rem-datetime').value = local;
  }
}

function switchTab(tab, btn) {
  currentTab = tab;
  document.querySelectorAll('.sp-tab').forEach(b => b.classList.remove('active'));
  btn.classList.add('active');
  document.getElementById('tab-reminder').style.display = tab === 'reminder' ? 'block' : 'none';
  document.getElementById('tab-notes').style.display    = tab === 'notes'    ? 'block' : 'none';
}

// ── REMINDER WEB ──
async function loadReminders() {
  const r = await fetch('/api/reminders');
  const data = await r.json();
  const list = document.getElementById('reminder-list');
  if (!data.reminders?.length) {
    list.innerHTML = '<div style="color:var(--text-muted);font-size:12px;text-align:center;padding:10px">Belum ada reminder aktif.</div>';
    return;
  }
  list.innerHTML = data.reminders.map(rem => {
    const rep = rem.repeat_type !== 'none' ? ` · ${uiIcon('refresh')} ${rem.repeat_type === 'daily' ? 'Harian' : 'Mingguan'}` : '';
    return `
    <div class="sp-item">
      <div class="sp-item-title">${uiIcon('note')} ${escapeHtml(rem.message)}</div>
      <div class="sp-item-sub">${uiIcon('clock')} ${new Date(rem.remind_at).toLocaleString('id-ID')}${rep}</div>
      <div class="sp-item-btns">
        <button class="sp-edit-btn" onclick="showEditReminder(${rem.id}, this)">${uiIcon('edit')} Edit</button>
        <button class="sp-del-btn" onclick="deleteReminderWeb(${rem.id})">${uiIcon('trash')} Hapus</button>
      </div>
    </div>`;
  }).join('');
}

async function addReminderWeb() {
  const message  = document.getElementById('rem-title').value.trim();
  const datetime = document.getElementById('rem-datetime').value;
  const repeat   = document.getElementById('rem-repeat').value;
  if (!message || !datetime) return alert('Isi pesan dan waktu dulu!');

  const r = await fetch('/api/reminders', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ message, remindAt: new Date(datetime).toISOString(), repeatType: repeat })
  });
  const data = await r.json();
  if (data.ok) {
    document.getElementById('rem-title').value = '';
    loadReminders();
  }
}

async function deleteReminderWeb(id) {
  await fetch(`/api/reminders/${id}`, { method: 'DELETE',  });
  loadReminders();
}

// ── NOTES WEB ──
async function loadNotes(tag = currentNoteTag, keyword = '') {
  const params = new URLSearchParams();
  if (tag)     params.set('tag', tag);
  if (keyword) params.set('q', keyword);

  const r = await fetch(`/api/notes?${params}`);
  const data = await r.json();
  const list = document.getElementById('notes-list');

  if (!data.notes?.length) {
    list.innerHTML = '<div style="color:var(--text-muted);font-size:12px;text-align:center;padding:10px">Belum ada catatan.</div>';
    return;
  }

  const tagIcons = { general:'note', server:'server', config:'settings', network:'globe', personal:'user' };
  list.innerHTML = data.notes.map(n => `
    <div class="sp-item">
      <div class="sp-item-title">${uiIcon(tagIcons[n.tag] || 'note')} ${escapeHtml(n.title)}</div>
      <div class="sp-item-sub">${new Date(n.created_at).toLocaleDateString('id-ID')}</div>
      <div class="sp-item-content">${escapeHtml(n.content.slice(0, 100))}${n.content.length > 100 ? '...' : ''}</div>
      <div class="sp-item-btns">
        <button class="sp-edit-btn" onclick="showEditNote(${n.id}, this)">${uiIcon('edit')} Edit</button>
        <button class="sp-del-btn" onclick="deleteNoteWeb(${n.id})">${uiIcon('trash')} Hapus</button>
      </div>
    </div>
  `).join('');
}

async function addNoteWeb() {
  const title   = document.getElementById('note-title').value.trim();
  const content = document.getElementById('note-content').value.trim();
  const tag     = document.getElementById('note-tag').value;
  if (!title || !content) return alert('Isi judul dan isi catatan!');

  const r = await fetch('/api/notes', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ title, content, tag })
  });
  const data = await r.json();
  if (data.ok) {
    document.getElementById('note-title').value   = '';
    document.getElementById('note-content').value = '';
    loadNotes();
  }
}

async function deleteNoteWeb(id) {
  await fetch(`/api/notes/${id}`, { method: 'DELETE',  });
  loadNotes(currentNoteTag);
}

function filterNotes(tag, btn) {
  currentNoteTag = tag;
  document.querySelectorAll('.sp-tag').forEach(t => t.classList.remove('active'));
  btn.classList.add('active');
  loadNotes(tag);
}

function searchNotesWeb() {
  const kw = document.getElementById('note-search').value.trim();
  loadNotes('', kw);
}

document.getElementById('note-search')?.addEventListener('keydown', e => {
  if (e.key === 'Enter') searchNotesWeb();
});

// ════════════════════════════════════
// REPORT SCHEDULE (Web)
// ════════════════════════════════════
async function loadReportSchedule() {
  const r = await fetch('/api/report-schedule');
  if (!r.ok) return;
  const data = await r.json();
  if (data.pagi)  document.getElementById('sched-pagi').value  = data.pagi;
  if (data.malam) document.getElementById('sched-malam').value = data.malam;
}

async function saveReportSchedule() {
  const pagi  = document.getElementById('sched-pagi').value;
  const malam = document.getElementById('sched-malam').value;

  const r = await fetch('/api/report-schedule', {
    method:  'POST',
    headers: { 'Content-Type': 'application/json' },
    body:    JSON.stringify({ pagi, malam })
  });
  const data = await r.json();
  if (data.ok) {
    const btn = document.getElementById('sched-save-btn');
    btn.innerHTML = `${uiIcon('check')} Tersimpan`;
    setTimeout(() => { btn.textContent = 'Simpan Jadwal'; }, 2000);
  }
}

// ════════════════════════════════════
// EDIT REMINDER
// ════════════════════════════════════

function showEditReminder(id, btn) {
  const item = btn.closest('.sp-item');
  if (!item || item.querySelector('.sp-edit-form')) return;
  const curMsg = item.querySelector('.sp-item-title')?.textContent.trim() || '';
  item.querySelector('.sp-item-btns').insertAdjacentHTML('beforebegin', `
    <div class="sp-edit-form">
      <input type="text" class="sp-edit-input" id="edit-rem-msg-${id}" value="${escapeHtml(curMsg)}" placeholder="Pesan...">
      <input type="datetime-local" class="sp-edit-input" id="edit-rem-dt-${id}">
      <select class="sp-edit-input" id="edit-rem-rep-${id}">
        <option value="none">Sekali saja</option>
        <option value="daily">Setiap hari</option>
        <option value="weekly">Setiap minggu</option>
      </select>
      <div style="display:flex;gap:6px;margin-top:4px">
        <button class="sp-submit" style="flex:1;padding:6px" onclick="saveEditReminder(${id})">${uiIcon('save')} Simpan</button>
        <button class="sp-del-btn" style="flex:1;padding:6px" onclick="cancelEdit(this)">${uiIcon('close')} Batal</button>
      </div>
    </div>`);
}

async function saveEditReminder(id) {
  const msg = document.getElementById(`edit-rem-msg-${id}`)?.value.trim();
  const dt  = document.getElementById(`edit-rem-dt-${id}`)?.value;
  const rep = document.getElementById(`edit-rem-rep-${id}`)?.value;
  if (!msg) return alert('Pesan tidak boleh kosong!');
  const body = { message: msg };
  if (dt)  body.remindAt   = new Date(dt).toISOString();
  if (rep) body.repeatType = rep;
  const r = await fetch(`/api/reminders/${id}`, {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body)
  });
  const d = await r.json();
  if (d.ok) loadReminders();
  else alert('Gagal: ' + (d.message || 'Unknown error'));
}

// ════════════════════════════════════
// EDIT NOTE
// ════════════════════════════════════

async function showEditNote(id, btn) {
  const item = btn.closest('.sp-item');
  if (!item || item.querySelector('.sp-edit-form')) return;
  const r = await fetch(`/api/notes/${id}`);
  const d = await r.json();
  if (!d.ok) return;
  const n = d.note;
  const tagsOpts = ['general','server','config','network','personal']
    .map(t => `<option value="${t}" ${t===n.tag?'selected':''}>${t}</option>`).join('');
  item.querySelector('.sp-item-btns').insertAdjacentHTML('beforebegin', `
    <div class="sp-edit-form">
      <input type="text" class="sp-edit-input" id="edit-note-title-${id}" value="${escapeHtml(n.title)}" placeholder="Judul...">
      <textarea class="sp-edit-input" id="edit-note-content-${id}" rows="4" placeholder="Isi catatan...">${escapeHtml(n.content)}</textarea>
      <select class="sp-edit-input" id="edit-note-tag-${id}">${tagsOpts}</select>
      <div style="display:flex;gap:6px;margin-top:4px">
        <button class="sp-submit" style="flex:1;padding:6px" onclick="saveEditNote(${id})">${uiIcon('save')} Simpan</button>
        <button class="sp-del-btn" style="flex:1;padding:6px" onclick="cancelEdit(this)">${uiIcon('close')} Batal</button>
      </div>
    </div>`);
}

async function saveEditNote(id) {
  const title   = document.getElementById(`edit-note-title-${id}`)?.value.trim();
  const content = document.getElementById(`edit-note-content-${id}`)?.value.trim();
  const tag     = document.getElementById(`edit-note-tag-${id}`)?.value;
  if (!title || !content) return alert('Judul dan isi tidak boleh kosong!');
  const r = await fetch(`/api/notes/${id}`, {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ title, content, tag })
  });
  const d = await r.json();
  if (d.ok) loadNotes(currentNoteTag);
  else alert('Gagal: ' + (d.message || 'Unknown error'));
}

function cancelEdit(btn) {
  btn.closest('.sp-edit-form')?.remove();
}


// ════════════════════════════════════
// PROXMOX CLUSTER WIZARD (WEB)
// ════════════════════════════════════

let pveCurrentStep = 1;
const PVE_TOTAL_STEPS = 5;

function openPveModal() {
  pveCurrentStep = 1;
  document.getElementById('pve-modal').style.display = 'flex';
  document.getElementById('pve-error').style.display = 'none';
  // Reset semua field
  ['pve-name','pve-host','pve-port','pve-user','pve-secret'].forEach(id => {
    const el = document.getElementById(id);
    if (el) { el.value = id === 'pve-port' ? '8006' : id === 'pve-user' ? 'root@pam' : ''; }
  });
  pveGoToStep(1);
  setTimeout(() => document.getElementById('pve-name')?.focus(), 100);
}

function closePveModal() {
  document.getElementById('pve-modal').style.display = 'none';
}

function pveGoToStep(step) {
  pveCurrentStep = step;
  // Sembunyikan semua step
  for (let i = 1; i <= PVE_TOTAL_STEPS; i++) {
    const el = document.getElementById(`pve-step-${i}`);
    if (el) el.style.display = i === step ? 'block' : 'none';
  }
  // Update progress dots
  document.querySelectorAll('.pve-step-dot').forEach(dot => {
    const s = parseInt(dot.dataset.step);
    dot.classList.toggle('active',    s === step);
    dot.classList.toggle('completed', s < step);
  });
  // Tombol back
  const backBtn = document.getElementById('pve-back-btn');
  const nextBtn = document.getElementById('pve-next-btn');
  if (backBtn) {
    backBtn.style.display = step > 1 ? 'inline-flex' : 'none';
    backBtn.innerHTML = `${uiIcon('back')} Kembali`;
  }
  if (nextBtn) nextBtn.innerHTML = step === PVE_TOTAL_STEPS ? `${uiIcon('save')} Simpan` : 'Lanjut';
  // Update summary di step 5
  if (step === PVE_TOTAL_STEPS) pveUpdateSummary();
  document.getElementById('pve-error').style.display = 'none';
  // Focus input aktif
  const inputs = ['pve-name','pve-host','pve-port','pve-user','pve-secret'];
  setTimeout(() => document.getElementById(inputs[step - 1])?.focus(), 80);
}

function pveUpdateSummary() {
  const el = document.getElementById('pve-summary');
  if (!el) return;
  el.innerHTML =
    `${uiIcon('pin')} Nama: <b>${escapeHtml(document.getElementById('pve-name').value)}</b><br>` +
    `${uiIcon('globe')} Host: <b>${escapeHtml(document.getElementById('pve-host').value)}:${escapeHtml(document.getElementById('pve-port').value)}</b><br>` +
    `${uiIcon('user')} User: <b>${escapeHtml(document.getElementById('pve-user').value)}</b>`;
}

function pveShowError(msg) {
  const el = document.getElementById('pve-error');
  el.textContent = msg;
  el.style.display = 'block';
}

async function pveWizardNext() {
  const step = pveCurrentStep;

  if (step === 1) {
    const val = document.getElementById('pve-name').value.trim();
    if (!val) return pveShowError('Nama cluster tidak boleh kosong.');
    if (!/^[\w\-]+$/.test(val)) return pveShowError('Nama hanya boleh huruf, angka, dan tanda -');
    pveGoToStep(2);

  } else if (step === 2) {
    const val = document.getElementById('pve-host').value.trim();
    if (!val) return pveShowError('IP atau hostname tidak boleh kosong.');
    pveGoToStep(3);

  } else if (step === 3) {
    const val = parseInt(document.getElementById('pve-port').value);
    if (isNaN(val) || val < 1 || val > 65535) return pveShowError('Port tidak valid. Biasanya 8006.');
    pveGoToStep(4);

  } else if (step === 4) {
    const val = document.getElementById('pve-user').value.trim();
    if (!val) return pveShowError('User tidak boleh kosong. Contoh: root@pam');
    pveGoToStep(5);

  } else if (step === 5) {
    // Submit
    const secret = document.getElementById('pve-secret').value.trim();
    if (!secret) return pveShowError('Token secret tidak boleh kosong.');

    const nextBtn = document.getElementById('pve-next-btn');
    nextBtn.innerHTML = `${uiIcon('refresh')} Menyimpan...`;
    nextBtn.disabled    = true;

    try {
      const r = await fetch('/api/proxmox/clusters', {
        method:  'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          name:   document.getElementById('pve-name').value.trim(),
          host:   document.getElementById('pve-host').value.trim(),
          port:   document.getElementById('pve-port').value,
          user:   document.getElementById('pve-user').value.trim(),
          secret,
        }),
      });
      const d = await r.json();
      if (d.ok) {
        closePveModal();
        if (document.getElementById('proxmox-panel')?.classList.contains('open')) await loadProxmoxPanel();
        // Tampilkan notif sukses di chat
        addMsg('assistant', 'SK', `Cluster **${document.getElementById('pve-name').value}** berhasil ditambahkan! Versi: ${d.version}`);
      } else {
        pveShowError(d.message || 'Gagal menyimpan cluster.');
      }
    } catch (err) {
      pveShowError('Koneksi error: ' + err.message);
    } finally {
      nextBtn.innerHTML = `${uiIcon('save')} Simpan`;
      nextBtn.disabled    = false;
    }
  }
}

function pveWizardBack() {
  if (pveCurrentStep > 1) pveGoToStep(pveCurrentStep - 1);
}

// Enter key support di modal
document.addEventListener('keydown', e => {
  if (document.getElementById('pve-modal')?.style.display === 'flex') {
    if (e.key === 'Enter')  { e.preventDefault(); pveWizardNext(); }
    if (e.key === 'Escape') closePveModal();
  }
});