-- Yayasan/Foundation
CREATE TABLE IF NOT EXISTS foundations (
    id SERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    address TEXT,
    phone VARCHAR(50),
    email VARCHAR(255),
    created_at TIMESTAMP DEFAULT NOW()
);

-- Sekolah
CREATE TABLE IF NOT EXISTS schools (
    id SERIAL PRIMARY KEY,
    foundation_id INTEGER REFERENCES foundations(id),
    name VARCHAR(255) NOT NULL,
    level VARCHAR(50) NOT NULL, -- SD, SMP, SMA, PT
    npsn VARCHAR(50),
    address TEXT,
    created_at TIMESTAMP DEFAULT NOW()
);

-- Users (Admin, Guru, Siswa)
CREATE TABLE IF NOT EXISTS users (
    id SERIAL PRIMARY KEY,
    school_id INTEGER REFERENCES schools(id),
    username VARCHAR(100) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    full_name VARCHAR(255) NOT NULL,
    role VARCHAR(50) NOT NULL, -- admin, teacher, student
    email VARCHAR(255),
    is_active BOOLEAN DEFAULT TRUE,
    created_at TIMESTAMP DEFAULT NOW()
);

-- Kelas
CREATE TABLE IF NOT EXISTS classes (
    id SERIAL PRIMARY KEY,
    school_id INTEGER REFERENCES schools(id),
    name VARCHAR(100) NOT NULL,
    grade VARCHAR(50) NOT NULL,
    academic_year VARCHAR(20) NOT NULL,
    teacher_id INTEGER REFERENCES users(id),
    created_at TIMESTAMP DEFAULT NOW()
);

-- Mata Pelajaran
CREATE TABLE IF NOT EXISTS subjects (
    id SERIAL PRIMARY KEY,
    school_id INTEGER REFERENCES schools(id),
    name VARCHAR(255) NOT NULL,
    code VARCHAR(50),
    created_at TIMESTAMP DEFAULT NOW()
);

-- Bank Soal
CREATE TABLE IF NOT EXISTS questions (
    id SERIAL PRIMARY KEY,
    subject_id INTEGER REFERENCES subjects(id),
    created_by INTEGER REFERENCES users(id),
    question_text TEXT NOT NULL,
    question_type VARCHAR(50) NOT NULL, -- multiple_choice, essay
    difficulty VARCHAR(50), -- easy, medium, hard
    options JSONB, -- ["A. ...", "B. ...", "C. ...", "D. ..."]
    correct_answer VARCHAR(500),
    explanation TEXT,
    created_at TIMESTAMP DEFAULT NOW()
);

-- Ujian/Test
CREATE TABLE IF NOT EXISTS tests (
    id SERIAL PRIMARY KEY,
    subject_id INTEGER REFERENCES subjects(id),
    created_by INTEGER REFERENCES users(id),
    title VARCHAR(255) NOT NULL,
    description TEXT,
    start_time TIMESTAMP NOT NULL,
    end_time TIMESTAMP NOT NULL,
    duration_minutes INTEGER NOT NULL,
    total_questions INTEGER NOT NULL,
    is_published BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP DEFAULT NOW()
);

-- Relasi Test-Questions
CREATE TABLE IF NOT EXISTS test_questions (
    id SERIAL PRIMARY KEY,
    test_id INTEGER REFERENCES tests(id) ON DELETE CASCADE,
    question_id INTEGER REFERENCES questions(id),
    order_number INTEGER NOT NULL,
    points INTEGER DEFAULT 10
);

-- Hasil Ujian
CREATE TABLE IF NOT EXISTS test_results (
    id SERIAL PRIMARY KEY,
    test_id INTEGER REFERENCES tests(id),
    student_id INTEGER REFERENCES users(id),
    answers JSONB, -- {"question_id": "answer", ...}
    score DECIMAL(5,2),
    started_at TIMESTAMP,
    submitted_at TIMESTAMP,
    is_completed BOOLEAN DEFAULT FALSE
);

-- Insert sample data for testing
INSERT INTO foundations (name, address, phone, email) VALUES 
('Yayasan Pendidikan Nusantara', 'Jl. Merdeka No. 1, Jakarta', '021-123456', 'info@ypn.or.id');

INSERT INTO schools (foundation_id, name, level, npsn, address) VALUES 
(1, 'SD Negeri 01', 'SD', '12345678', 'Jl. Pendidikan No. 1'),
(1, 'SMP Negeri 01', 'SMP', '87654321', 'Jl. Sekolah No. 2'),
(1, 'SMA Negeri 01', 'SMA', '11223344', 'Jl. Belajar No. 3'),
(1, 'Universitas Nusantara', 'PT', '55667788', 'Jl. Kampus No. 4');

-- Sample users (passwords are hashed with bcrypt in real app)
INSERT INTO users (school_id, username, password_hash, full_name, role, email) VALUES 
(1, 'admin_sd', '$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewqBMGQfOjBqOqOq', 'Admin SD', 'admin', 'admin@sd.com'),
(2, 'guru_smp', '$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewqBMGQfOjBqOqOq', 'Guru SMP', 'teacher', 'guru@smp.com'),
(3, 'siswa_sma', '$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewqBMGQfOjBqOqOq', 'Siswa SMA', 'student', 'siswa@sma.com');

-- Sample classes
INSERT INTO classes (school_id, name, grade, academic_year, teacher_id) VALUES 
(1, 'Kelas 1A', '1', '2024/2025', 1),
(2, 'Kelas 7A', '7', '2024/2025', 2),
(3, 'Kelas 10A', '10', '2024/2025', 2);

-- Sample subjects
INSERT INTO subjects (school_id, name, code) VALUES 
(1, 'Matematika', 'MTK'),
(2, 'Bahasa Indonesia', 'BIND'),
(3, 'Fisika', 'FS');

-- Sample questions
INSERT INTO questions (subject_id, created_by, question_text, question_type, difficulty, options, correct_answer, explanation) VALUES 
(1, 1, '2 + 2 = ?', 'multiple_choice', 'easy', '["3", "4", "5", "6"]', 'B', 'Penjumlahan dasar'),
(2, 2, 'Ibu pergi ke pasar', 'multiple_choice', 'easy', '["Subjek", "Predikat", "Objek", 'Keterangan']', 'B', 'Predikat adalah kata kerja'),
(3, 2, 'Apa satuan gaya?', 'multiple_choice', 'medium', '["Newton", "Joule", "Watt", "Volt"]', 'A', 'Satuan gaya adalah Newton');
