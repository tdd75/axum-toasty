// Simulates signed-in people using the Files app: open the page, browse, search,
// preview, share, rename and now and then upload, with human pauses in between.
// Sessions come from `runbook run bench-seed`, so login and Turnstile are never hit.
import http from 'k6/http';
import { check, group, sleep } from 'k6';
import { SharedArray } from 'k6/data';

const BASE_URL = (__ENV.BASE_URL || 'http://localhost:3000').replace(/\/+$/, '');
const API_URL = (__ENV.API_URL || BASE_URL).replace(/\/+$/, '');
const VUS = Number(__ENV.VUS || 50);
const RAMP = __ENV.RAMP || '30s';
const HOLD = __ENV.HOLD || '3m';

const sessions = new SharedArray('sessions', () =>
    JSON.parse(open(__ENV.SESSIONS || './bench-sessions.json')),
);

export const options = {
    // Keep the session cookies across visits like a browser does.
    noCookiesReset: true,
    scenarios: {
        people: {
            executor: 'ramping-vus',
            startVUs: 0,
            stages: [
                { duration: RAMP, target: VUS },
                { duration: HOLD, target: VUS },
            ],
            gracefulRampDown: '10s',
            gracefulStop: '10s',
        },
    },
    thresholds: {
        http_req_failed: ['rate<0.01'],
        'http_req_duration{kind:page}': ['p(95)<1500'],
        'http_req_duration{kind:api}': ['p(95)<800'],
    },
    summaryTrendStats: ['avg', 'med', 'p(90)', 'p(95)', 'p(99)', 'max'],
};

let state = null;

export default function () {
    if (!state) state = signIn();

    group('open app', () => openApp(state));
    const actions = randomInt(4, 10);
    for (let i = 0; i < actions; i++) {
        think(3, 12);
        doSomething(state);
    }
    // Leaves the tab idle before coming back.
    think(10, 30);
}

function signIn() {
    const session = sessions[(__VU - 1) % sessions.length];
    const jar = http.cookieJar();
    jar.set(BASE_URL, 'access_token', session.access);
    jar.set(BASE_URL, 'refresh_token', session.refresh);
    if (API_URL !== BASE_URL) {
        jar.set(API_URL, 'access_token', session.access);
        jar.set(API_URL, 'refresh_token', session.refresh);
    }
    return { folders: [], files: [], folderId: null, assetsLoaded: false };
}

function openApp(s) {
    const page = http.get(`${BASE_URL}/user/files`, tagged('page', 'GET /user/files'));
    check(page, { 'files page 200': (r) => r.status === 200 });

    // First visit downloads the app bundle; afterwards the browser cache serves it.
    if (!s.assetsLoaded && page.status === 200) {
        const assets = [...new Set(page.body.match(/\/_app\/immutable\/[^"'\s)]+\.(?:js|css)/g) || [])];
        http.batch(assets.slice(0, 20).map((path) => ['GET', `${BASE_URL}${path}`, null, tagged('asset', 'GET asset')]));
        s.assetsLoaded = true;
    }

    s.folderId = null;
    listRoot(s);
}

function doSomething(s) {
    const roll = Math.random() * 100;
    if (roll < 35) group('open folder', () => openFolder(s));
    else if (roll < 50) group('back to root', () => listRoot(s));
    else if (roll < 65) group('search', () => search(s));
    else if (roll < 75) group('sort', () => listFiles(s, s.folderId, 'name'));
    else if (roll < 90) group('preview file', () => preview(s));
    else if (roll < 94) group('share link', () => share(s));
    else if (roll < 97) group('rename file', () => rename(s));
    else group('upload file', () => upload(s));
}

function listRoot(s) {
    s.folderId = null;
    const [files, folders] = http.batch([
        ['GET', fileListUrl(null, '-created_at'), null, tagged('api', 'GET /file/')],
        ['GET', `${API_URL}/api/v1/folder/`, null, tagged('api', 'GET /folder/')],
    ]);
    remember(s, files, folders);
}

function openFolder(s) {
    const folder = pick(s.folders);
    if (!folder) return listRoot(s);
    s.folderId = folder.id;
    const [detail, files, folders] = http.batch([
        ['GET', `${API_URL}/api/v1/folder/${folder.id}/`, null, tagged('api', 'GET /folder/{id}/')],
        ['GET', fileListUrl(folder.id, '-created_at'), null, tagged('api', 'GET /file/')],
        ['GET', `${API_URL}/api/v1/folder/?parent_id=${folder.id}`, null, tagged('api', 'GET /folder/')],
    ]);
    check(detail, { 'folder detail 200': (r) => r.status === 200 });
    remember(s, files, folders);
}

function listFiles(s, folderId, order) {
    const res = http.get(fileListUrl(folderId, order), tagged('api', 'GET /file/'));
    remember(s, res, null);
}

function search(s) {
    const term = pick(['Doc', 'Document 1', 'pdf', 'Folder', 'report']);
    const [files] = http.batch([
        ['GET', `${API_URL}/api/v1/file/?page=1&page_size=50&order_by=-created_at&name=${encodeURIComponent(term)}`, null, tagged('api', 'GET /file/ search')],
        ['GET', `${API_URL}/api/v1/folder/?name=${encodeURIComponent(term)}`, null, tagged('api', 'GET /folder/ search')],
    ]);
    check(files, { 'search 200': (r) => r.status === 200 });
}

function preview(s) {
    const file = pick(s.files);
    if (!file) return;
    const res = http.get(`${API_URL}/api/v1/file/${file.id}/`, tagged('api', 'GET /file/{id}/'));
    check(res, { 'file detail 200': (r) => r.status === 200 });
}

function share(s) {
    const file = pick(s.files);
    if (!file) return;
    const res = http.post(`${API_URL}/api/v1/file/${file.id}/share/`, null, tagged('api', 'POST /file/{id}/share/'));
    check(res, { 'share 200': (r) => r.status === 200 });
    const token = json(res)?.share_token;
    if (token) {
        // The recipient opens the link without an account.
        const opened = http.get(`${API_URL}/api/v1/share/${token}/`, {
            ...tagged('api', 'GET /share/{token}/'),
            redirects: 0,
            jar: new http.CookieJar(),
        });
        check(opened, { 'share link opens': (r) => r.status < 400 });
    }
    think(2, 5);
    http.del(`${API_URL}/api/v1/file/${file.id}/share/`, null, tagged('api', 'DELETE /file/{id}/share/'));
}

function rename(s) {
    const file = pick(s.files);
    if (!file) return;
    const res = http.patch(
        `${API_URL}/api/v1/file/${file.id}/`,
        JSON.stringify({ name: file.name }),
        { ...tagged('api', 'PATCH /file/{id}/'), headers: { 'Content-Type': 'application/json' } },
    );
    check(res, { 'rename 200': (r) => r.status === 200 });
}

function upload(s) {
    const body = 'x'.repeat(2048);
    const presign = http.post(
        `${API_URL}/api/v1/upload/presign/`,
        JSON.stringify({ kind: 'file', content_type: 'text/plain', size: body.length, file_name: `note-${__VU}-${__ITER}.txt` }),
        { ...tagged('api', 'POST /upload/presign/'), headers: { 'Content-Type': 'application/json' } },
    );
    const presigned = json(presign);
    if (!check(presign, { 'presign 200': (r) => r.status === 200 }) || !presigned) return;

    const put = http.request(presigned.method, presigned.upload_url, body, {
        headers: presigned.headers,
        tags: { kind: 'storage', name: 'PUT object' },
    });
    if (!check(put, { 'object stored': (r) => r.status < 300 })) return;

    const created = http.post(
        `${API_URL}/api/v1/file/`,
        JSON.stringify({ upload_id: presigned.upload_id, folder_id: s.folderId, on_conflict: 'keep_both' }),
        { ...tagged('api', 'POST /file/'), headers: { 'Content-Type': 'application/json' } },
    );
    check(created, { 'file created': (r) => r.status === 201 || r.status === 200 });
}

function remember(s, files, folders) {
    check(files, { 'file list 200': (r) => r.status === 200 });
    const fileBody = json(files);
    if (fileBody?.items?.length) s.files = fileBody.items;
    if (folders) {
        const folderBody = json(folders);
        if (folderBody?.items?.length) s.folders = folderBody.items;
    }
}

function fileListUrl(folderId, order) {
    const folder = folderId === null ? '' : `&folder_id=${folderId}`;
    return `${API_URL}/api/v1/file/?page=1&page_size=50&order_by=${order}${folder}`;
}

function tagged(kind, name) {
    return { tags: { kind, name } };
}

function json(res) {
    try {
        return res.json();
    } catch {
        return null;
    }
}

function pick(items) {
    return items.length ? items[Math.floor(Math.random() * items.length)] : null;
}

function randomInt(min, max) {
    return min + Math.floor(Math.random() * (max - min + 1));
}

function think(min, max) {
    sleep(min + Math.random() * (max - min));
}
