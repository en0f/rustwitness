/* Rustwitness UI — Client-side JavaScript */

// State
let currentPage = 1;
const perPage = 20;
let currentQuery = '';
let totalResults = 0;

// DOM refs (set after DOMContentLoaded)
let galleryView, detailView, resultsGrid, pageInfo, prevBtn, nextBtn;
let searchInput, statsBar, detailContent;

// ---- API helpers ----

async function api(path) {
    const resp = await fetch(path);
    if (!resp.ok) throw new Error('API error: ' + resp.status);
    return resp.json();
}

// ---- Router (hash-based) ----

function navigate(hash) {
    window.location.hash = hash;
}

function handleRoute() {
    const hash = window.location.hash || '#/';
    if (hash.startsWith('#/detail/')) {
        const id = hash.replace('#/detail/', '');
        showDetailView(id);
    } else {
        showGalleryView();
    }
}

function showGalleryView() {
    galleryView.style.display = '';
    detailView.style.display = 'none';
    loadResults(currentPage);
    loadStats();
}

function showDetailView(id) {
    galleryView.style.display = 'none';
    detailView.style.display = '';
    loadDetail(id);
}

// ---- Gallery ----

async function loadResults(page) {
    if (page === undefined) page = 1;
    currentPage = page;
    try {
        const url = currentQuery
            ? '/api/search?q=' + encodeURIComponent(currentQuery) + '&page=' + page + '&per_page=' + perPage
            : '/api/results?page=' + page + '&per_page=' + perPage;
        const results = await api(url);
        renderGallery(results);
    } catch (e) {
        resultsGrid.innerHTML = '<div class="error-banner">Failed to load results: ' + escapeHtml(e.message) + '</div>';
    }
}

function renderGallery(results) {
    if (!results || results.length === 0) {
        resultsGrid.innerHTML = '<div class="empty-state"><h2>No results found</h2><p>Run a scan to get started, or adjust your search.</p></div>';
        updatePagination(0);
        return;
    }

    let html = '';
    for (const r of results) {
        const id = r.id;
        const title = truncate(r.title || 'Untitled', 60);
        const url = truncate(r.url || '', 80);
        const badgeClass = statusBadgeClass(r.response_code, r.failed);
        const badgeText = r.failed ? 'FAIL' : (r.response_code || '?');

        html += '<div class="card" onclick="navigate(\'#/detail/' + id + '\')">';

        if (r.screenshot_path && !r.failed) {
            html += '<img class="card-thumbnail" loading="lazy" src="/api/results/' + id + '/screenshot" alt="Screenshot" onerror="this.outerHTML=\'<div class=card-thumbnail-placeholder>No screenshot</div>\'">';
        } else {
            html += '<div class="card-thumbnail-placeholder">' + (r.failed ? escapeHtml(truncate(r.failed_reason || 'Failed', 40)) : 'No screenshot') + '</div>';
        }

        html += '<div class="card-body">';
        html += '<div class="card-title">' + escapeHtml(title) + '</div>';
        html += '<div class="card-url">' + escapeHtml(url) + '</div>';
        html += '<div class="card-meta"><span class="badge ' + badgeClass + '">' + escapeHtml(String(badgeText)) + '</span></div>';
        html += '</div></div>';
    }

    resultsGrid.innerHTML = html;
    updatePagination(results.length);
}

function updatePagination(count) {
    const totalPages = Math.max(1, Math.ceil(totalResults / perPage));
    pageInfo.textContent = 'Page ' + currentPage + (totalResults > 0 ? ' of ' + totalPages : '');
    prevBtn.disabled = currentPage <= 1;
    nextBtn.disabled = count < perPage;
}

// ---- Stats ----

async function loadStats() {
    try {
        const s = await api('/api/stats');
        totalResults = s.total_results || 0;
        statsBar.innerHTML =
            '<span><span class="stat-dot success"></span> ' + (s.successful || 0) + ' ok</span>' +
            '<span><span class="stat-dot fail"></span> ' + (s.failed || 0) + ' failed</span>' +
            '<span><span class="stat-dot tech"></span> ' + (s.total_technologies || 0) + ' techs</span>' +
            '<span>' + totalResults + ' total</span>';
        // Re-update pagination with correct total
        updatePagination(document.querySelectorAll('.card').length);
    } catch (e) {
        statsBar.innerHTML = '<span>Stats unavailable</span>';
    }
}

// ---- Search ----

let searchTimeout;
function handleSearch(value) {
    clearTimeout(searchTimeout);
    searchTimeout = setTimeout(function () {
        currentQuery = value.trim();
        currentPage = 1;
        loadResults(1);
    }, 300);
}

// ---- Detail ----

async function loadDetail(id) {
    detailContent.innerHTML = '<p>Loading...</p>';
    try {
        const r = await api('/api/results/' + id);
        renderDetail(r);
    } catch (e) {
        detailContent.innerHTML = '<div class="error-banner">Failed to load result: ' + escapeHtml(e.message) + '</div>';
    }
}

function renderDetail(r) {
    let html = '';

    // Screenshot
    if (r.screenshot_path && !r.failed) {
        html += '<img class="detail-screenshot" src="/api/results/' + r.id + '/screenshot" alt="Screenshot" onerror="this.outerHTML=\'<div class=detail-no-screenshot>Screenshot not available</div>\'">';
    } else {
        html += '<div class="detail-no-screenshot">' + (r.failed ? 'Scan failed' : 'No screenshot') + '</div>';
    }

    // Title + URL
    html += '<div class="detail-title">' + escapeHtml(r.title || 'Untitled') + ' ';
    html += '<span class="badge ' + statusBadgeClass(r.response_code, r.failed) + '">' + escapeHtml(r.failed ? 'FAIL' : String(r.response_code || '?')) + '</span>';
    html += '</div>';
    html += '<div class="detail-url">' + escapeHtml(r.url) + '</div>';

    // Metadata table
    html += '<div class="section"><h3 class="section-title">Metadata</h3>';
    html += '<table class="data-table"><tbody>';
    html += metaRow('URL', r.url);
    html += metaRow('Final URL', r.final_url);
    html += metaRow('Status Code', r.response_code);
    html += metaRow('Reason', r.response_reason);
    html += metaRow('Protocol', r.proto);
    html += metaRow('Content-Length', r.content_length);
    html += metaRow('PDF', r.is_pdf ? 'Yes' : 'No');
    html += metaRow('Created At', r.created_at ? formatDate(r.created_at) : null);
    if (r.failed) {
        html += metaRow('Failed Reason', r.failed_reason);
    }
    if (r.perception_hash) {
        html += metaRow('Perception Hash', r.perception_hash);
    }
    html += '</tbody></table></div>';

    // Headers
    if (r.headers && r.headers.length > 0) {
        html += '<div class="section"><h3 class="section-title">Response Headers (' + r.headers.length + ')</h3>';
        html += '<table class="data-table" id="headers-table"><thead><tr>';
        html += '<th onclick="sortTable(\'headers-table\', 0)">Key <span class="sort-arrow">&#9650;</span></th>';
        html += '<th onclick="sortTable(\'headers-table\', 1)">Value <span class="sort-arrow">&#9650;</span></th>';
        html += '</tr></thead><tbody>';
        for (const h of r.headers) {
            html += '<tr><td>' + escapeHtml(h.key) + '</td><td>' + escapeHtml(h.value) + '</td></tr>';
        }
        html += '</tbody></table></div>';
    }

    // TLS
    if (r.tls) {
        html += '<div class="section"><h3 class="section-title">TLS Certificate</h3>';
        html += '<table class="data-table"><tbody>';
        html += metaRow('Subject CN', r.tls.subject_cn);
        html += metaRow('Issuer CN', r.tls.issuer_cn);
        html += metaRow('DNS Names', r.tls.dns_names);
        html += metaRow('Valid From', r.tls.not_before ? formatDate(r.tls.not_before) : null);
        html += metaRow('Valid Until', r.tls.not_after ? formatDate(r.tls.not_after) : null);
        html += metaRow('Serial Number', r.tls.serial_number);
        html += '</tbody></table></div>';
    }

    // Technologies
    if (r.technologies && r.technologies.length > 0) {
        html += '<div class="section"><h3 class="section-title">Technologies (' + r.technologies.length + ')</h3>';
        html += '<div class="tech-list">';
        for (const t of r.technologies) {
            html += '<span class="tech-badge">' + escapeHtml(t.name);
            if (t.version) html += ' <span class="tech-version">' + escapeHtml(t.version) + '</span>';
            if (t.category) html += ' <span class="tech-category">(' + escapeHtml(t.category) + ')</span>';
            html += '</span>';
        }
        html += '</div></div>';
    }

    // Console Logs
    if (r.console_logs) {
        html += '<details><summary>Console Logs</summary>';
        html += '<pre>' + escapeHtml(prettyJson(r.console_logs)) + '</pre></details>';
    }

    // Network Logs
    if (r.network_logs) {
        html += '<details><summary>Network Logs</summary>';
        html += '<pre>' + escapeHtml(prettyJson(r.network_logs)) + '</pre></details>';
    }

    // Delete button
    html += '<div class="section" style="margin-top:2rem">';
    html += '<button class="delete-btn" onclick="deleteResult(' + r.id + ')">Delete Result</button>';
    html += '</div>';

    detailContent.innerHTML = html;
}

// ---- Delete ----

async function deleteResult(id) {
    if (!confirm('Delete this result? This cannot be undone.')) return;
    try {
        const resp = await fetch('/api/results/' + id, { method: 'DELETE' });
        if (!resp.ok) throw new Error('Delete failed: ' + resp.status);
        navigate('#/');
    } catch (e) {
        alert('Failed to delete: ' + e.message);
    }
}

// ---- Table sorting ----

const sortState = {};

function sortTable(tableId, colIndex) {
    const table = document.getElementById(tableId);
    if (!table) return;
    const tbody = table.querySelector('tbody');
    const rows = Array.from(tbody.querySelectorAll('tr'));
    const key = tableId + ':' + colIndex;
    const asc = sortState[key] = !sortState[key];

    rows.sort(function (a, b) {
        const aText = a.cells[colIndex].textContent.toLowerCase();
        const bText = b.cells[colIndex].textContent.toLowerCase();
        return asc ? aText.localeCompare(bText) : bText.localeCompare(aText);
    });

    for (const row of rows) {
        tbody.appendChild(row);
    }
}

// ---- Helpers ----

function escapeHtml(str) {
    if (str === null || str === undefined) return '';
    return String(str).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
}

function truncate(str, len) {
    if (!str) return '';
    return str.length > len ? str.substring(0, len) + '...' : str;
}

function statusBadgeClass(code, failed) {
    if (failed) return 'badge-failed';
    if (!code) return 'badge-failed';
    if (code >= 200 && code < 300) return 'badge-2xx';
    if (code >= 300 && code < 400) return 'badge-3xx';
    if (code >= 400 && code < 500) return 'badge-4xx';
    return 'badge-5xx';
}

function metaRow(label, value) {
    if (value === null || value === undefined || value === '') return '';
    return '<tr><td><strong>' + escapeHtml(label) + '</strong></td><td>' + escapeHtml(String(value)) + '</td></tr>';
}

function formatDate(dateStr) {
    try {
        const d = new Date(dateStr);
        return d.toLocaleString();
    } catch (e) {
        return dateStr;
    }
}

function prettyJson(str) {
    try {
        return JSON.stringify(JSON.parse(str), null, 2);
    } catch (e) {
        return str;
    }
}

// ---- Theme ----

function toggleTheme() {
    const current = document.documentElement.getAttribute('data-theme');
    const next = current === 'dark' ? 'light' : 'dark';
    document.documentElement.setAttribute('data-theme', next);
    localStorage.setItem('rustwitness-theme', next);
    updateThemeButton(next);
}

function updateThemeButton(theme) {
    const btn = document.getElementById('theme-btn');
    if (btn) btn.textContent = theme === 'dark' ? 'Light Mode' : 'Dark Mode';
}

// ---- Init ----

document.addEventListener('DOMContentLoaded', function () {
    // Cache DOM refs
    galleryView = document.getElementById('gallery-view');
    detailView = document.getElementById('detail-view');
    resultsGrid = document.getElementById('results-grid');
    pageInfo = document.getElementById('page-info');
    prevBtn = document.getElementById('prev-btn');
    nextBtn = document.getElementById('next-btn');
    searchInput = document.getElementById('search-input');
    statsBar = document.getElementById('stats-bar');
    detailContent = document.getElementById('detail-content');

    // Theme
    var savedTheme = localStorage.getItem('rustwitness-theme') || 'dark';
    document.documentElement.setAttribute('data-theme', savedTheme);
    updateThemeButton(savedTheme);

    // Search
    searchInput.addEventListener('input', function () {
        handleSearch(this.value);
    });

    // Pagination
    prevBtn.addEventListener('click', function () {
        if (currentPage > 1) loadResults(currentPage - 1);
    });
    nextBtn.addEventListener('click', function () {
        loadResults(currentPage + 1);
    });

    // Route
    window.addEventListener('hashchange', handleRoute);
    handleRoute();
});
