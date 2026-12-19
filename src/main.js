import './style.css';
import { invoke } from '@tauri-apps/api/core';

const app = document.querySelector('#app');
const state = {
  games: [],
  activeView: 'library',
  selectedGameId: null,
  systemInfo: null,
  runtime: { status: 'not-installed', name: 'Wine', version: 'Not installed' },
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
    state.systemInfo = { os: 'Browser preview', architecture: navigator.platform || 'Unknown', appVersion: '0.1.0' };
    return;
  }
  try {
    const [games, systemInfo] = await Promise.all([
      invoke('list_games'),
      invoke('get_system_info'),
    ]);
    state.games = games;
    state.systemInfo = systemInfo;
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
        <span class="game-status">${game.executablePath ? 'Imported' : 'Needs setup'}</span>
      </div>
      <div class="game-card-info">
        <strong>${escapeHtml(game.name)}</strong>
        <span>${escapeHtml(game.executablePath || 'Executable not selected')}</span>
      </div>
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
        <nav class="navigation">
          ${navButton('library', 'Library', icons.library)}
          ${navButton('runtimes', 'Runtimes', icons.runtimes)}
          ${navButton('compatibility', 'Compatibility', icons.compatibility)}
        </nav>
        <div class="sidebar-bottom">
          ${navButton('settings', 'Settings', icons.settings)}
          <div class="sidebar-version">GAMEBRIDGE <span>0.1.0 · PREVIEW</span></div>
        </div>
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
    render();
  }));
  app.querySelectorAll('[data-game-id]').forEach((button) => button.addEventListener('click', () => {
    state.selectedGameId = button.dataset.gameId;
    render();
  }));
  app.querySelector('#add-game')?.addEventListener('click', showAddGame);
  app.querySelector('#save-game')?.addEventListener('click', saveGame);
  app.querySelector('#close-modal')?.addEventListener('click', closeModal);
}

function navButton(view, label, icon) {
  return `<button class="nav-button ${state.activeView === view ? 'active' : ''}" data-view="${view}">${icon}<span>${label}</span></button>`;
}

function renderView() {
  if (state.activeView === 'library') {
    if (!state.games.length) return `
      <div class="empty-state"><div class="empty-icon">▧</div><h2>Your library is waiting</h2><p>Add a Windows game executable to create your first game entry. You can build and test the library on Windows; running Windows games requires the macOS runtime.</p><button class="secondary-button" id="empty-add" onclick="document.querySelector('#add-game')?.click()">＋ Add your first game</button></div>
      <div class="library-footer"><span>0 GAMES</span><span>COMPATIBILITY ENGINE NOT CONNECTED</span></div>`;
    return `<div class="library-grid">${state.games.map(gameCard).join('')}</div><div class="library-footer"><span>${state.games.length} GAMES</span><span>RUNTIME: ${escapeHtml(state.runtime.version.toUpperCase())}</span></div>`;
  }
  if (state.activeView === 'runtimes') return `
    <div class="runtime-card"><div class="runtime-icon">W</div><div class="runtime-copy"><div class="eyebrow">WINDOWS COMPATIBILITY</div><h2>Wine</h2><p>Wine provides the Windows API compatibility layer used to run Windows applications without a Windows installation.</p><div class="runtime-meta"><span>OPEN SOURCE</span><span>LGPL</span><span>APPLE SILICON TARGET</span></div></div><div class="runtime-state"><span class="status-dot"></span> Not installed</div></div>
    <div class="notice"><strong>Runtime installation is not implemented yet.</strong><p>This first milestone establishes the application shell and game catalogue. Runtime downloads and installation will be implemented on macOS, where they can be validated properly.</p></div>`;
  if (state.activeView === 'compatibility') return `<div class="placeholder-panel"><div class="empty-icon">⌁</div><h2>Compatibility profiles</h2><p>Game-specific Wine versions, graphics backends, dependencies and known fixes will live here. Profiles are designed to be portable JSON data.</p><span class="tag">PROFILE ENGINE · PLANNED</span></div>`;
  return `<div class="settings-grid"><div class="setting-card"><span class="eyebrow">ENVIRONMENT</span><h3>${escapeHtml(state.systemInfo?.os || 'Unknown')}</h3><p>Detected operating system</p></div><div class="setting-card"><span class="eyebrow">ARCHITECTURE</span><h3>${escapeHtml(state.systemInfo?.architecture || 'Unknown')}</h3><p>Detected host architecture</p></div><div class="setting-card"><span class="eyebrow">APPLICATION</span><h3>0.1.0</h3><p>Development preview</p></div></div><div class="notice"><strong>Development mode</strong><p>GameBridge is currently a development scaffold. Windows is used for application and data-layer development; native runtime integration and game testing happen on Apple Silicon.</p></div>`;
}

function showAddGame() {
  document.querySelector('#modal-root').innerHTML = `
    <div class="modal-backdrop" id="modal-backdrop"><div class="modal" role="dialog" aria-modal="true" aria-labelledby="modal-title">
      <div class="modal-header"><div><div class="eyebrow">LIBRARY MANAGEMENT</div><h2 id="modal-title">Add a game</h2></div><button class="icon-button" id="close-modal" aria-label="Close">×</button></div>
      <label for="game-name">Game name</label><input id="game-name" placeholder="e.g. The Witcher 3" autocomplete="off" />
      <label for="game-path">Windows executable path</label><input id="game-path" placeholder="C:\\Games\\Example\\game.exe" autocomplete="off" />
      <p class="field-hint">On Windows, use this to test the library and metadata workflow. This does not run the Windows executable.</p>
      <div class="modal-actions"><button class="secondary-button" id="close-modal">Cancel</button><button class="primary-button" id="save-game">Add to library</button></div>
    </div></div>`;
  document.querySelector('#save-game').addEventListener('click', saveGame);
  document.querySelectorAll('#close-modal').forEach((button) => button.addEventListener('click', closeModal));
  document.querySelector('#game-name').focus();
}

async function saveGame() {
  const name = document.querySelector('#game-name')?.value.trim();
  const executablePath = document.querySelector('#game-path')?.value.trim();
  if (!name) return toast('Enter a game name.');
  try {
    let game;
    if (isTauri()) {
      game = await invoke('add_game', { name, executablePath: executablePath || null });
    } else {
      game = { id: crypto.randomUUID(), name, executablePath: executablePath || null, artwork: null, addedAt: new Date().toISOString() };
      state.games.push(game);
      localStorage.setItem('gamebridge.games', JSON.stringify(state.games));
    }
    state.games.push(...(!isTauri() ? [] : [game]));
    closeModal();
    render();
    toast(`${name} added to your library.`);
  } catch (error) {
    toast(`Could not add game: ${error}`);
  }
}

function closeModal() { document.querySelector('#modal-root').innerHTML = ''; }
function toast(message) {
  const root = document.querySelector('#toast-root');
  if (!root) return;
  root.innerHTML = `<div class="toast">${escapeHtml(message)}</div>`;
  setTimeout(() => { root.innerHTML = ''; }, 3200);
}

await refresh();
render();
