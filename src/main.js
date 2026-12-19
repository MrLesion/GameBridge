import './style.css';
import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';

const app = document.querySelector('#app');
const state = {
  games: [],
  activeView: 'library',
  selectedGameId: null,
  systemInfo: null,
  runtimes: [],
  runtimeSelections: {},
};

const icons = {
  library: '<svg viewBox="0 0 24 24"><rect x="3" y="4" width="8" height="16" rx="1.5"/><rect x="13" y="4" width="8" height="7" rx="1.5"/><rect x="13" y="13" width="8" height="7" rx="1.5"/></svg>',
  runtimes: '<svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M8 8h8M8 12h8M8 16h4"/></svg>',
  compatibility: '<svg viewBox="0 0 24 24"><path d="M12 3 20 7v5c0 5-3.5 8-8 9-4.5-1-8-4-8-9V7l8-4Z"/><path d="m9 12 2 2 4-4"/></svg>',
  settings: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="m19.4 15 .1.1 1.4 1.1-1.4 2.4-1.7-.6a8 8 0 0 1-1.8 1l-.3 1.8h-2.8l-.3-1.8a8 8 0 0 1-1.8-1l-1.7.6-1.4-2.4 1.4-1.1a7 7 0 0 1 0-2l-1.4-1.1 1.4-2.4 1.7.6a8 8 0 0 1 1.8-1l.3-1.8h2.8l.3 1.8a8 8 0 0 1 1.8 1l1.7-.6 1.4 2.4-1.4 1.1a7 7 0 0 1 0 2Z" transform="translate(-1 -1)"/></svg>',
};

function isTauri() {
  return Boolean(window.__TAURI_INTERNALS__);
}

async function refresh() {
  if (!isTauri()) {
    state.games = JSON.parse(localStorage.getItem('gamebridge.games') || '[]');
    state.systemInfo = { os: 'Browser preview', architecture: navigator.platform || 'Unknown', appVersion: '0.2.0' };
    state.runtimes = [];
    return;
  }
  try {
    const [games, systemInfo, runtimes] = await Promise.all([
      invoke('list_games'),
      invoke('get_system_info'),
      invoke('list_runtimes'),
    ]);
    state.games = games;
    state.systemInfo = systemInfo;
    state.runtimes = runtimes;
    // Load runtime selections for all games.
    const selections = {};
    for (const game of games) {
      try {
        const selection = await invoke('get_game_runtime_selection', { gameId: game.id });
        if (selection) selections[game.id] = selection.runtimeId;
      } catch { /* no selection */ }
    }
    state.runtimeSelections = selections;
  } catch (error) {
    console.error('Unable to load GameBridge state:', error);
    toast(String(error));
  }
}

function escapeHtml(value = '') {
  return String(value).replace(/[&<>"']/g, (char) => ({
    '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;',
  })[char]);
}

function gameCard(game) {
  const selected = state.selectedGameId === game.id;
  return `
    <button class="game-card ${selected ? 'is-selected' : ''}" data-game-id="${escapeHtml(game.id)}">
      <div class="game-art ${game.artwork ? 'has-art' : ''}" ${game.artwork ? `style="background-image:url('${escapeHtml(game.artwork)}')"` : ''}>
        <span class="game-art-placeholder">${escapeHtml((game.name || '?').slice(0, 1).toUpperCase())}</span>
        <span class="game-status">NOT ASSESSED</span>
      </div>
      <div class="game-card-info"><strong>${escapeHtml(game.name)}</strong><span>${escapeHtml(game.executablePath || 'Executable not selected')}</span></div>
    </button>`;
}

function render() {
  const title = {
    library: ['Game library', 'Your Windows games, together in one place.'],
    runtimes: ['Runtime manager', 'Manage the open-source components that power GameBridge.'],
    compatibility: ['Compatibility', 'Profiles and configuration recommendations.'],
    settings: ['Settings', 'Application and system information.'],
  }[state.activeView];

  app.innerHTML = `
    <div class="shell">
      <aside class="sidebar">
        <div class="brand"><div class="brand-mark">G</div><div><strong>GameBridge</strong><span>WINDOWS GAMING ON MAC</span></div></div>
        <div class="nav-label">WORKSPACE</div>
        <nav class="navigation">${navButton('library', 'Library', icons.library)}${navButton('runtimes', 'Runtimes', icons.runtimes)}${navButton('compatibility', 'Compatibility', icons.compatibility)}</nav>
        <div class="sidebar-bottom">${navButton('settings', 'Settings', icons.settings)}<div class="sidebar-version">GAMEBRIDGE <span>0.2.0 · PREVIEW</span></div></div>
      </aside>
      <main class="main-content">
        <header class="topbar"><div class="breadcrumb">GAMEBRIDGE <span>/</span> ${escapeHtml(state.activeView.toUpperCase())}</div><div class="system-pill"><i></i>${escapeHtml(state.systemInfo?.os || 'Detecting system')}</div></header>
        <section class="page-heading"><div><div class="eyebrow">YOUR COLLECTION</div><h1>${title[0]}</h1><p>${title[1]}</p></div>${state.activeView === 'library' ? '<button class="primary-button" id="add-game"><span>＋</span> Add game</button>' : ''}</section>
        ${renderView()}
      </main>
    </div>
    <div id="modal-root"></div><div id="toast-root" aria-live="polite"></div>`;

  app.querySelectorAll('[data-view]').forEach((button) => button.addEventListener('click', () => {
    state.activeView = button.dataset.view;
    state.selectedGameId = null;
    render();
  }));
  app.querySelectorAll('[data-game-id]').forEach((button) => button.addEventListener('click', () => {
    state.selectedGameId = button.dataset.gameId;
    showGameDetails(button.dataset.gameId);
  }));
  app.querySelector('#add-game')?.addEventListener('click', showAddGame);
  app.querySelector('#empty-add')?.addEventListener('click', showAddGame);
  app.querySelectorAll('[data-install-runtime]').forEach((button) => button.addEventListener('click', () => {
    installRuntime(button.dataset.installRuntime, button.dataset.version);
  }));
  app.querySelectorAll('[data-remove-runtime]').forEach((button) => button.addEventListener('click', () => {
    removeRuntime(button.dataset.removeRuntime);
  }));
}

function navButton(view, label, icon) {
  return `<button class="nav-button ${state.activeView === view ? 'active' : ''}" data-view="${view}">${icon}<span>${label}</span></button>`;
}

function renderView() {
  if (state.activeView === 'library') {
    if (!state.games.length) return `
      <div class="empty-state"><div class="empty-icon">▧</div><h2>Your library is waiting</h2><p>Add a Windows game executable to create your first game entry. You can build and test the library on Windows; running Windows games requires the macOS runtime.</p><button class="secondary-button" id="empty-add">＋ Add your first game</button></div>
      <div class="library-footer"><span>0 GAMES</span><span>COMPATIBILITY ENGINE NOT CONNECTED</span></div>`;
    return `<div class="library-grid">${state.games.map(gameCard).join('')}</div><div class="library-footer"><span>${state.games.length} GAMES</span><span>${state.runtimes.filter((r) => r.isInstalled).length} RUNTIME(S) INSTALLED</span></div>`;
  }
  if (state.activeView === 'runtimes') {
    if (!isTauri()) {
      return `<div class="empty-state"><div class="empty-icon">⚙</div><h2>Runtime manager</h2><p>Runtime management is available in the desktop app. Open GameBridge on your Mac to manage Wine runtimes.</p></div>`;
    }
    if (!state.runtimes.length) {
      return `<div class="empty-state"><div class="empty-icon">⚙</div><h2>No runtimes available</h2><p>No runtime catalog entries found. Runtime packages will be available on Apple Silicon macOS.</p></div>`;
    }
    const runtimeCards = state.runtimes.map((rt) => {
      const statusClass = rt.isInstalled ? 'installed' : (rt.isMock ? 'mock' : 'available');
      const statusLabel = rt.isInstalled ? rt.state : (rt.isMock ? 'SIMULATED' : 'Available');
      const actions = rt.isInstalled
        ? `<button class="secondary-button" data-remove-runtime="${escapeHtml(rt.runtimeId)}">Remove</button>`
        : `<button class="primary-button" data-install-runtime="${escapeHtml(rt.runtimeId)}" data-version="${escapeHtml(rt.version)}">Install</button>`;
      const mockBadge = rt.isMock ? '<span class="tag tag-mock">SIMULATED · NOT REAL WINE</span>' : '';
      return `
        <div class="runtime-card">
          <div class="runtime-icon">${rt.isMock ? 'M' : 'W'}</div>
          <div class="runtime-copy">
            <div class="eyebrow">${escapeHtml(rt.providerId.toUpperCase())} RUNTIME</div>
            <h2>${escapeHtml(rt.displayName)}</h2>
            <p>Version ${escapeHtml(rt.version)} · ${rt.isMock ? 'Simulated provider for development' : 'Compatibility runtime'}</p>
            <div class="runtime-meta">${mockBadge}<span>${rt.isInstalled ? 'INSTALLED' : 'AVAILABLE'}</span>${rt.supportedOnHost ? '<span>HOST COMPATIBLE</span>' : '<span>UNSUPPORTED HOST</span>'}</div>
          </div>
          <div class="runtime-state">
            <span class="status-dot ${statusClass}"></span> ${escapeHtml(statusLabel)}
            <div class="runtime-actions">${actions}</div>
          </div>
        </div>`;
    }).join('');
    const mockNotice = state.runtimes.some((rt) => rt.isMock)
      ? `<div class="notice notice-warning"><strong>Simulated runtime provider active.</strong><p>You are running on Windows with a mock runtime provider. Install and remove operations are simulated and do not download or execute real Wine binaries. Real runtime management requires Apple Silicon macOS.</p></div>`
      : '';
    return `${runtimeCards}${mockNotice}`;
  }
  if (state.activeView === 'compatibility') return `<div class="placeholder-panel"><div class="empty-icon">⌁</div><h2>Compatibility profiles</h2><p>Game-specific Wine versions, graphics backends, dependencies and known fixes will live here. Profiles are designed to be portable JSON data.</p><span class="tag">PROFILE ENGINE · PLANNED</span></div>`;
  return `<div class="settings-grid"><div class="setting-card"><span class="eyebrow">ENVIRONMENT</span><h3>${escapeHtml(state.systemInfo?.os || 'Unknown')}</h3><p>Detected operating system</p></div><div class="setting-card"><span class="eyebrow">ARCHITECTURE</span><h3>${escapeHtml(state.systemInfo?.architecture || 'Unknown')}</h3><p>Detected host architecture</p></div><div class="setting-card"><span class="eyebrow">APPLICATION</span><h3>0.2.0</h3><p>Development preview</p></div></div><div class="notice"><strong>Development mode</strong><p>Windows is used for application and data-layer development; native runtime integration and game testing happen on Apple Silicon.</p></div>`;
}

async function installRuntime(runtimeId, version) {
  if (!isTauri()) return;
  try {
    toast(`Installing ${runtimeId}...`);
    await invoke('install_runtime', {
      request: { runtimeId, version, simulateFailure: false },
    });
    await refresh();
    render();
    toast(`${runtimeId} installed (simulated).`);
  } catch (error) {
    toast(`Install failed: ${error}`);
  }
}

async function removeRuntime(runtimeId) {
  if (!isTauri()) return;
  try {
    // Check if games are using this runtime first.
    const gamesUsing = await invoke('get_games_using_runtime', { runtimeId });
    if (gamesUsing.length > 0) {
      const confirmed = confirm(
        `This runtime is selected by ${gamesUsing.length} game(s). Removing it will leave those games unconfigured. Continue?`
      );
      if (!confirmed) return;
      // Clear selections first.
      for (const gameId of gamesUsing) {
        await invoke('clear_game_runtime_selection', { gameId });
      }
    }
    await invoke('remove_runtime', { runtimeId });
    await refresh();
    render();
    toast(`${runtimeId} removed.`);
  } catch (error) {
    toast(`Remove failed: ${error}`);
  }
}

function showAddGame() {
  document.querySelector('#modal-root').innerHTML = `
    <div class="modal-backdrop" id="modal-backdrop"><div class="modal" role="dialog" aria-modal="true" aria-labelledby="modal-title">
      <div class="modal-header"><div><div class="eyebrow">LIBRARY MANAGEMENT</div><h2 id="modal-title">Add a game</h2></div><button class="icon-button" id="close-modal" aria-label="Close">×</button></div>
      <label for="game-name">Game name <span class="optional-label">OPTIONAL WHEN AN EXE IS SELECTED</span></label>
      <input id="game-name" placeholder="e.g. The Witcher 3" autocomplete="off" />
      <label for="game-path">Windows executable</label>
      <div class="file-picker-row"><input id="game-path" placeholder="Select a .exe file" autocomplete="off" readonly /><button class="secondary-button" id="browse-exe" type="button">Browse…</button></div>
      <p class="field-hint">GameBridge registers the selected executable in your library. It does not confirm compatibility or run the game at this stage.</p>
      <div class="modal-error" id="modal-error" role="alert"></div>
      <div class="modal-actions"><button class="secondary-button" id="cancel-game">Cancel</button><button class="primary-button" id="save-game">Add to library</button></div>
    </div></div>`;

  document.querySelector('#browse-exe').addEventListener('click', selectExecutable);
  document.querySelector('#save-game').addEventListener('click', saveGame);
  document.querySelectorAll('#close-modal, #cancel-game').forEach((button) => button.addEventListener('click', closeModal));
  document.querySelector('#game-path').addEventListener('change', suggestNameFromPath);
  document.querySelector('#game-name').focus();
}

async function selectExecutable() {
  if (!isTauri()) {
    setModalError('The native file picker is available in the desktop app. In browser preview, add a game by name.');
    return;
  }
  try {
    const selected = await open({
      multiple: false,
      directory: false,
      fileAccessMode: 'scoped',
      filters: [{ name: 'Windows executable', extensions: ['exe'] }],
    });
    if (selected === null) return;
    document.querySelector('#game-path').value = selected;
    suggestNameFromPath();
    setModalError('');
  } catch (error) {
    setModalError(`Could not open file picker: ${error}`);
  }
}

function suggestNameFromPath() {
  const nameInput = document.querySelector('#game-name');
  const path = document.querySelector('#game-path')?.value || '';
  if (!nameInput || nameInput.value.trim() || !path) return;
  const filename = path.split(/[\\/]/).pop() || '';
  nameInput.value = filename.replace(/\.exe$/i, '').trim();
}

async function saveGame() {
  const name = document.querySelector('#game-name')?.value.trim() || '';
  const executablePath = document.querySelector('#game-path')?.value.trim() || '';
  if (!name && !executablePath) {
    setModalError('Enter a game name or select a Windows .exe file.');
    return;
  }
  try {
    let game;
    if (isTauri()) {
      game = await invoke('add_game', { request: { name: name || null, executablePath: executablePath || null } });
      state.games.unshift(game);
    } else {
      if (!name) {
        setModalError('Enter a game name in browser preview. Native executable import requires the desktop app.');
        return;
      }
      game = { id: crypto.randomUUID(), name, executablePath: null, artwork: null, addedAt: new Date().toISOString() };
      state.games.unshift(game);
      localStorage.setItem('gamebridge.games', JSON.stringify(state.games));
    }
    closeModal();
    render();
    toast(`${game.name} added to your library.`);
  } catch (error) {
    setModalError(String(error));
  }
}

async function showGameDetails(gameId) {
  const game = state.games.find((entry) => entry.id === gameId);
  if (!game) return;

  // Load available installed runtimes for selection.
  let installedRuntimes = [];
  let currentSelection = null;
  if (isTauri()) {
    try {
      installedRuntimes = state.runtimes.filter((r) => r.isInstalled && r.state === 'Installed');
      const selection = await invoke('get_game_runtime_selection', { gameId });
      currentSelection = selection?.runtimeId || null;
    } catch { /* ignore */ }
  }

  const runtimeOptions = installedRuntimes.length > 0
    ? `<div class="detail-row"><span>RUNTIME</span><strong>
        <select id="game-runtime-select" class="runtime-select">
          <option value="">-- No runtime selected --</option>
          ${installedRuntimes.map((rt) => `<option value="${escapeHtml(rt.runtimeId)}" ${currentSelection === rt.runtimeId ? 'selected' : ''}>${escapeHtml(rt.displayName)} (${escapeHtml(rt.version)})${rt.isMock ? ' [SIMULATED]' : ''}</option>`).join('')}
        </select>
      </strong></div>`
    : `<div class="detail-row"><span>RUNTIME</span><strong class="detail-path">No installed runtimes available</strong></div>`;

  const mockNotice = installedRuntimes.some((r) => r.isMock)
    ? `<p class="field-hint field-hint-warning">Simulated runtimes are for development only. They do not execute real Windows applications.</p>`
    : '';

  document.querySelector('#modal-root').innerHTML = `
    <div class="modal-backdrop" id="modal-backdrop"><section class="modal details-modal" role="dialog" aria-modal="true" aria-labelledby="details-title">
      <div class="modal-header"><div><div class="eyebrow">GAME DETAILS</div><h2 id="details-title">${escapeHtml(game.name)}</h2></div><button class="icon-button" id="close-details" aria-label="Close">×</button></div>
      <div class="detail-row"><span>LIBRARY STATUS</span><strong>Registered · Not assessed</strong></div>
      <div class="detail-row"><span>EXECUTABLE</span><strong class="detail-path">${escapeHtml(game.executablePath || 'Not selected')}</strong></div>
      ${runtimeOptions}
      <div class="detail-row"><span>ADDED</span><strong>${escapeHtml(new Date(game.addedAt).toLocaleString())}</strong></div>
      ${mockNotice}
      <p class="field-hint">Registration only records the game and its executable location. Runtime selection persists your choice but does not launch the game.</p>
      <div class="modal-actions"><button class="primary-button" id="close-details-action">Done</button></div>
    </section></div>`;

  document.querySelectorAll('#close-details, #close-details-action').forEach((button) => button.addEventListener('click', closeModal));

  const select = document.querySelector('#game-runtime-select');
  if (select) {
    select.addEventListener('change', async () => {
      if (!isTauri()) return;
      try {
        if (select.value) {
          await invoke('set_game_runtime_selection', {
            request: { gameId, runtimeId: select.value },
          });
          state.runtimeSelections[gameId] = select.value;
          toast('Runtime selection saved.');
        } else {
          await invoke('clear_game_runtime_selection', { gameId });
          delete state.runtimeSelections[gameId];
          toast('Runtime selection cleared.');
        }
      } catch (error) {
        toast(`Could not save selection: ${error}`);
      }
    });
  }
}

function setModalError(message) {
  const element = document.querySelector('#modal-error');
  if (element) element.textContent = message;
}

function closeModal() { document.querySelector('#modal-root').innerHTML = ''; }
function toast(message) {
  const root = document.querySelector('#toast-root');
  if (!root) return;
  root.innerHTML = `<div class="toast">${escapeHtml(message)}</div>`;
  setTimeout(() => { root.innerHTML = ''; }, 3200);
}

refresh()
  .then(() => {
    render();
  })
  .catch((error) => {
    console.error('Unable to initialize GameBridge:', error);
    render();
  });
