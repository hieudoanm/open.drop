const $ = (id) => document.getElementById(id);
const params = new URLSearchParams(location.search);
let token = params.get('token') || localStorage.getItem('opendrop-token') || '';
if (params.get('token')) {
  localStorage.setItem('opendrop-token', token);
  history.replaceState(null, '', location.pathname);
}
let cwd = '';
let entries = [];
let readonly = false;

function toast(message) {
  const el = $('toast');
  el.textContent = message;
  el.classList.add('show');
  clearTimeout(toast.timer);
  toast.timer = setTimeout(() => el.classList.remove('show'), 2800);
}

function joinPath(base, name) {
  return [base, name].filter(Boolean).join('/').replace(/\/+/g, '/');
}

function parentPath(path) {
  const parts = path.split('/').filter(Boolean);
  parts.pop();
  return parts.join('/');
}

function formatBytes(bytes) {
  if (!bytes) return '—';
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) { value /= 1024; unit += 1; }
  return `${value >= 10 || unit === 0 ? value.toFixed(0) : value.toFixed(1)} ${units[unit]}`;
}

function formatTime(seconds) {
  if (!seconds) return '';
  return new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(seconds * 1000));
}

function api(path, options = {}) {
  const sep = path.includes('?') ? '&' : '?';
  return fetch(`${path}${sep}token=${encodeURIComponent(token)}`, options);
}

function showAuth(show) {
  $('auth').classList.toggle('hidden', !show);
  $('app').classList.toggle('hidden', show);
}

async function loadInfo() {
  const response = await api('/api/info');
  if (!response.ok) return;
  const info = await response.json();
  readonly = info.readonly;
  $('server-copy').textContent = `${info.root} · ${readonly ? 'read-only' : 'read-write'} · local only`;
  $('new-folder').disabled = readonly;
}

async function load(path = cwd) {
  const response = await api(`/api/list?path=${encodeURIComponent(path)}`);
  if (response.status === 401) { showAuth(true); return; }
  if (!response.ok) { toast(await response.text()); return; }
  showAuth(false);
  const data = await response.json();
  cwd = data.path;
  entries = data.entries;
  render();
}

function renderCrumbs() {
  const box = $('crumbs');
  box.textContent = '';
  const root = document.createElement('button');
  root.textContent = 'OpenDrop';
  root.onclick = () => load('');
  box.appendChild(root);
  let path = '';
  for (const part of cwd.split('/').filter(Boolean)) {
    path = joinPath(path, part);
    const label = document.createElement('span');
    label.textContent = '›';
    box.appendChild(label);
    const button = document.createElement('button');
    button.textContent = part;
    const target = path;
    button.onclick = () => load(target);
    box.appendChild(button);
  }
}

function render() {
  renderCrumbs();
  const list = $('list');
  list.textContent = '';
  if (!entries.length) {
    const empty = document.createElement('div');
    empty.className = 'empty';
    empty.textContent = 'This folder is empty. Upload something from another device.';
    list.appendChild(empty);
    return;
  }
  for (const entry of entries) {
    const row = document.createElement('div');
    row.className = 'row';
    const name = document.createElement('a');
    name.className = 'file-name';
    name.href = entry.is_dir ? '#' : `/api/download?path=${encodeURIComponent(entry.path)}&token=${encodeURIComponent(token)}`;
    name.innerHTML = `<span class="icon">${entry.is_dir ? '⌘' : '↓'}</span><span></span>`;
    name.querySelector('span:last-child').textContent = entry.name;
    if (entry.is_dir) {
      name.onclick = (event) => { event.preventDefault(); load(entry.path); };
    }
    const meta = document.createElement('div');
    meta.className = 'meta';
    meta.textContent = entry.is_dir ? 'Folder' : `${formatBytes(entry.size)} · ${formatTime(entry.modified)}`;
    const actions = document.createElement('div');
    actions.className = 'row-actions';
    if (!entry.is_dir) {
      const down = document.createElement('button');
      down.textContent = 'Download';
      down.onclick = () => { location.href = `/api/download?path=${encodeURIComponent(entry.path)}&token=${encodeURIComponent(token)}`; };
      actions.appendChild(down);
    }
    if (!readonly) {
      const del = document.createElement('button');
      del.className = 'danger';
      del.textContent = 'Delete';
      del.onclick = () => removeEntry(entry);
      actions.appendChild(del);
    }
    row.append(name, meta, actions);
    list.appendChild(row);
  }
}

async function removeEntry(entry) {
  if (!confirm(`Delete ${entry.name}?`)) return;
  const response = await api('/api/delete', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ path: entry.path })
  });
  if (!response.ok) { toast(await response.text()); return; }
  toast(`Deleted ${entry.name}`);
  load();
}

function transferRow(name) {
  const item = document.createElement('div');
  item.className = 'transfer';
  item.innerHTML = '<div class="transfer-top"><span></span><strong>0%</strong></div><progress max="100" value="0"></progress>';
  item.querySelector('span').textContent = name;
  $('transfers').appendChild(item);
  return item;
}

function uploadOne(file, relative) {
  return new Promise((resolve, reject) => {
    const row = transferRow(relative);
    const xhr = new XMLHttpRequest();
    const target = joinPath(cwd, relative);
    xhr.open('PUT', `/api/upload?path=${encodeURIComponent(target)}&token=${encodeURIComponent(token)}`);
    xhr.setRequestHeader('content-type', 'application/octet-stream');
    xhr.upload.onprogress = (event) => {
      if (!event.lengthComputable) return;
      const pct = Math.round((event.loaded / event.total) * 100);
      row.querySelector('strong').textContent = `${pct}%`;
      row.querySelector('progress').value = pct;
    };
    xhr.onload = () => {
      row.remove();
      if (xhr.status >= 200 && xhr.status < 300) resolve(); else reject(new Error(xhr.responseText || `HTTP ${xhr.status}`));
    };
    xhr.onerror = () => { row.remove(); reject(new Error('network error')); };
    xhr.send(file);
  });
}

async function readEntryFiles(entry, prefix = '') {
  if (entry.isFile) {
    const file = await new Promise((resolve, reject) => entry.file(resolve, reject));
    return [{ file, relative: `${prefix}${file.name}` }];
  }
  if (!entry.isDirectory) return [];
  const reader = entry.createReader();
  const children = [];
  while (true) {
    const batch = await new Promise((resolve, reject) => reader.readEntries(resolve, reject));
    if (!batch.length) break;
    children.push(...batch);
  }
  const nested = [];
  for (const child of children) {
    nested.push(...await readEntryFiles(child, `${prefix}${entry.name}/`));
  }
  return nested;
}

async function droppedFiles(dataTransfer) {
  const entries = [...dataTransfer.items]
    .map((item) => item.webkitGetAsEntry ? item.webkitGetAsEntry() : null)
    .filter(Boolean);
  if (!entries.length) return [...dataTransfer.files];
  const files = [];
  for (const entry of entries) {
    try { files.push(...await readEntryFiles(entry)); }
    catch { toast(`Could not read ${entry.name}`); }
  }
  return files;
}

async function uploadFiles(files) {
  if (readonly) { toast('This OpenDrop server is read-only'); return; }
  const queue = [...files];
  if (!queue.length) return;
  let failed = 0;
  const workers = Array.from({ length: Math.min(3, queue.length) }, async () => {
    while (queue.length) {
      const item = queue.shift();
      const file = item.file || item;
      const relative = item.relative || file.webkitRelativePath || file.name;
      try { await uploadOne(file, relative); }
      catch (error) { failed += 1; toast(error.message); }
    }
  });
  await Promise.all(workers);
  toast(failed ? `${failed} upload${failed === 1 ? '' : 's'} failed` : 'Upload complete');
  load();
}

$('pick-files').onclick = () => $('files').click();
$('pick-folder').onclick = () => $('folder').click();
$('files').onchange = (event) => { uploadFiles(event.target.files); event.target.value = ''; };
$('folder').onchange = (event) => { uploadFiles(event.target.files); event.target.value = ''; };
$('refresh').onclick = () => load();
$('copy-link').onclick = async () => {
  const url = `${location.origin}/?token=${encodeURIComponent(token)}`;
  try { await navigator.clipboard.writeText(url); toast('Link copied'); }
  catch { prompt('Copy OpenDrop link', url); }
};
$('new-folder').onclick = async () => {
  const name = prompt('New folder name');
  if (!name) return;
  const response = await api('/api/mkdir', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ path: joinPath(cwd, name) })
  });
  if (!response.ok) { toast(await response.text()); return; }
  load();
};
$('save-token').onclick = () => {
  token = $('token-input').value.trim();
  localStorage.setItem('opendrop-token', token);
  loadInfo(); load('');
};
$('token-input').addEventListener('keydown', (event) => { if (event.key === 'Enter') $('save-token').click(); });

const drop = $('drop');
['dragenter', 'dragover'].forEach((name) => drop.addEventListener(name, (event) => {
  event.preventDefault(); drop.classList.add('over');
}));
['dragleave', 'drop'].forEach((name) => drop.addEventListener(name, (event) => {
  event.preventDefault(); drop.classList.remove('over');
}));
drop.addEventListener('drop', async (event) => uploadFiles(await droppedFiles(event.dataTransfer)));
document.addEventListener('dragover', (event) => event.preventDefault());
document.addEventListener('drop', (event) => event.preventDefault());

if (!token) showAuth(true);
loadInfo();
load('');
