// CBT App - Frontend Logic
const API = '/api';

function getToken() { return localStorage.getItem('token'); }
function getUser() { return JSON.parse(localStorage.getItem('user') || 'null'); }

function logout() {
    localStorage.removeItem('token');
    localStorage.removeItem('user');
    window.location.href = '/login';
}

async function apiFetch(path, options = {}) {
    const headers = options.headers || {};
    if (getToken()) headers['Authorization'] = 'Bearer ' + getToken();
    if (options.body && !headers['Content-Type']) headers['Content-Type'] = 'application/json';
    const res = await fetch(API + path, { ...options, headers });
    if (res.status === 401) { logout(); throw new Error('Unauthorized'); }
    return res.json();
}

async function loadSchools() {
    try {
        const schools = await apiFetch('/schools');
        const sel = document.getElementById('regSchool');
        if (!sel) return;
        sel.innerHTML = schools.map(s => `<option value="${s.id}">${s.name} (${s.level})</option>`).join('');
    } catch (e) { console.error(e); }
}

async function handleLogin(e) {
    e.preventDefault();
    const errEl = document.getElementById('loginError');
    errEl.classList.add('hidden');
    try {
        const data = await apiFetch('/auth/login', {
            method: 'POST',
            body: JSON.stringify({
                username: document.getElementById('username').value,
                password: document.getElementById('password').value,
            }),
        });
        if (data.token) {
            localStorage.setItem('token', data.token);
            localStorage.setItem('user', JSON.stringify(data));
            window.location.href = '/dashboard';
        } else {
            errEl.textContent = data.error || 'Login gagal';
            errEl.classList.remove('hidden');
        }
    } catch (err) {
        errEl.textContent = 'Login gagal: ' + err.message;
        errEl.classList.remove('hidden');
    }
}

async function handleRegister(e) {
    e.preventDefault();
    const msg = document.getElementById('regMsg');
    try {
        const data = await apiFetch('/auth/register', {
            method: 'POST',
            body: JSON.stringify({
                school_id: parseInt(document.getElementById('regSchool').value),
                username: document.getElementById('regUsername').value,
                password: document.getElementById('regPassword').value,
                full_name: document.getElementById('regFullName').value,
                role: document.getElementById('regRole').value,
            }),
        });
        msg.textContent = data.message || data.error;
        msg.className = data.message ? 'success' : 'error';
        msg.classList.remove('hidden');
    } catch (err) {
        msg.textContent = 'Registrasi gagal';
        msg.className = 'error';
        msg.classList.remove('hidden');
    }
}

async function renderDashboard() {
    const user = getUser();
    if (!user) { window.location.href = '/login'; return; }

    const el = document.getElementById('content');
    el.innerHTML = `
        <div class="navbar">
            <div><strong>${user.full_name}</strong> <span class="badge badge-sma">${user.role}</span></div>
            <div class="nav-links">
                ${user.role !== 'student' ? '<a href="#" onclick="showCreateQuestion()">Buat Soal</a><a href="#" onclick="showCreateTest()">Buat Ujian</a>' : ''}
                <a href="#" onclick="logout()">Logout</a>
            </div>
        </div>
        <div class="stats-grid" id="stats"></div>
        <h2 style="color:white">Daftar Ujian</h2>
        <div class="test-list" id="testList">Memuat...</div>
    `;

    try {
        const [tests, questions, schools] = await Promise.all([
            apiFetch('/tests'),
            apiFetch('/questions'),
            apiFetch('/schools'),
        ]);
        document.getElementById('stats').innerHTML = `
            <div class="stat-card"><h3>${schools.length}</h3><p>Sekolah</p></div>
            <div class="stat-card"><h3>${tests.length}</h3><p>Ujian</p></div>
            <div class="stat-card"><h3>${questions.length}</h3><p>Bank Soal</p></div>
        `;
        document.getElementById('testList').innerHTML = tests.length === 0
            ? '<div class="card">Belum ada ujian tersedia.</div>'
            : tests.map(t => `
                <div class="test-item">
                    <div>
                        <strong>${t.title}</strong><br>
                        <small>${new Date(t.start_time).toLocaleString('id-ID')} - ${new Date(t.end_time).toLocaleString('id-ID')}</small><br>
                        <small>${t.total_questions} soal | ${t.duration_minutes} menit</small>
                    </div>
                    <div>
                        ${t.is_published && user.role === 'student'
                            ? `<button class="btn btn-success btn-sm" onclick="startTest(${t.id})">Mulai Ujian</button>`
                            : t.is_published ? '<span class="badge badge-sd">Published</span>' : '<span class="badge badge-smp">Draft</span>'}
                        ${user.role !== 'student' ? `<button class="btn btn-sm btn-primary" onclick="viewResults(${t.id})">Hasil</button>` : ''}
                    </div>
                </div>
            `).join('');
    } catch (e) {
        document.getElementById('testList').innerHTML = '<div class="card error">Gagal memuat data: ' + e.message + '</div>';
    }
}

async function showCreateQuestion() {
    const el = document.getElementById('content');
    el.innerHTML = `
        <div class="navbar"><h2 style="color:#667eea">Buat Soal Baru</h2><a href="/dashboard">← Kembali</a></div>
        <div class="card">
            <form id="qForm">
                <div class="form-row">
                    <div class="form-group"><label>Mata Pelajaran ID</label><input type="number" id="qSubject" value="1" required></div>
                    <div class="form-group"><label>Tipe</label><select id="qType"><option value="multiple_choice">Pilihan Ganda</option><option value="essay">Esai</option></select></div>
                    <div class="form-group"><label>Kesulitan</label><select id="qDiff"><option value="easy">Mudah</option><option value="medium">Sedang</option><option value="hard">Sulit</option></select></div>
                </div>
                <div class="form-group"><label>Pertanyaan</label><textarea id="qText" rows="3" required style="width:100%;padding:0.6rem;border:2px solid #e0e0e0;border-radius:8px"></textarea></div>
                <div class="form-row">
                    <div class="form-group"><label>Opsi A</label><input type="text" id="optA" required></div>
                    <div class="form-group"><label>Opsi B</label><input type="text" id="optB" required></div>
                    <div class="form-group"><label>Opsi C</label><input type="text" id="optC"></div>
                    <div class="form-group"><label>Opsi D</label><input type="text" id="optD"></div>
                </div>
                <div class="form-row">
                    <div class="form-group"><label>Jawaban Benar</label><select id="qAnswer"><option>A</option><option>B</option><option>C</option><option>D</option></select></div>
                    <div class="form-group"><label>Penjelasan</label><input type="text" id="qExplain"></div>
                </div>
                <button class="btn btn-primary" type="submit">Simpan Soal</button>
            </form>
            <p id="qMsg"></p>
        </div>
    `;
    document.getElementById('qForm').addEventListener('submit', async (ev) => {
        ev.preventDefault();
        const opts = [document.getElementById('optA').value, document.getElementById('optB').value];
        if (document.getElementById('optC').value) opts.push(document.getElementById('optC').value);
        if (document.getElementById('optD').value) opts.push(document.getElementById('optD').value);
        const user = getUser();
        const data = await apiFetch('/questions', {
            method: 'POST',
            body: JSON.stringify({
                subject_id: parseInt(document.getElementById('qSubject').value),
                created_by: user.user_id,
                question_text: document.getElementById('qText').value,
                question_type: document.getElementById('qType').value,
                difficulty: document.getElementById('qDiff').value,
                options: opts,
                correct_answer: document.getElementById('qAnswer').value,
                explanation: document.getElementById('qExplain').value || null,
            }),
        });
        document.getElementById('qMsg').textContent = data.message || data.error;
    });
}

async function showCreateTest() {
    const questions = await apiFetch('/questions');
    const el = document.getElementById('content');
    el.innerHTML = `
        <div class="navbar"><h2 style="color:#667eea">Buat Ujian Baru</h2><a href="/dashboard">← Kembali</a></div>
        <div class="card">
            <form id="tForm">
                <div class="form-row">
                    <div class="form-group"><label>Judul</label><input type="text" id="tTitle" required></div>
                    <div class="form-group"><label>Mapel ID</label><input type="number" id="tSubject" value="1" required></div>
                </div>
                <div class="form-row">
                    <div class="form-group"><label>Mulai</label><input type="datetime-local" id="tStart" required></div>
                    <div class="form-group"><label>Selesai</label><input type="datetime-local" id="tEnd" required></div>
                    <div class="form-group"><label>Durasi (menit)</label><input type="number" id="tDuration" value="60" required></div>
                </div>
                <div class="form-group"><label>Pilih Soal</label>
                    <div style="max-height:250px;overflow:auto;border:1px solid #eee;padding:0.5rem;border-radius:8px">
                        ${questions.map(q => `<label style="display:block"><input type="checkbox" class="qCheck" value="${q.id}"> [${q.id}] ${q.question_text.substring(0,60)}</label>`).join('')}
                    </div>
                </div>
                <button class="btn btn-primary" type="submit">Simpan Ujian</button>
            </form>
            <p id="tMsg"></p>
        </div>
    `;
    document.getElementById('tForm').addEventListener('submit', async (ev) => {
        ev.preventDefault();
        const qids = [...document.querySelectorAll('.qCheck:checked')].map(c => parseInt(c.value));
        const user = getUser();
        const data = await apiFetch('/tests', {
            method: 'POST',
            body: JSON.stringify({
                subject_id: parseInt(document.getElementById('tSubject').value),
                created_by: user.user_id,
                title: document.getElementById('tTitle').value,
                description: null,
                start_time: new Date(document.getElementById('tStart').value).toISOString(),
                end_time: new Date(document.getElementById('tEnd').value).toISOString(),
                duration_minutes: parseInt(document.getElementById('tDuration').value),
                question_ids: qids,
            }),
        });
        document.getElementById('tMsg').textContent = data.message || data.error;
    });
}

async function viewResults(testId) {
    const results = await apiFetch('/results/' + testId);
    const el = document.getElementById('content');
    el.innerHTML = `
        <div class="navbar"><h2 style="color:#667eea">Hasil Ujian #${testId}</h2><a href="/dashboard">← Kembali</a></div>
        <table>
            <tr><th>ID</th><th>Siswa</th><th>Nilai</th><th>Selesai</th></tr>
            ${results.map(r => `<tr><td>${r.student_id}</td><td>${r.student_id}</td><td><strong>${r.score ?? '-'}</strong></td><td>${r.submitted_at ? new Date(r.submitted_at).toLocaleString('id-ID') : '-'}</td></tr>`).join('')}
        </table>
    `;
}

async function startTest(testId) {
    // Simplified: student takes test with sample answers via submit endpoint
    const answers = {};
    alert('Mode ujian dimulai. Dalam implementasi penuh, soal ditampilkan di sini dengan timer.');
    // Example submission:
    // await apiFetch('/results/submit', { method:'POST', body: JSON.stringify({test_id: testId, student_id: getUser().user_id, answers}) });
}
