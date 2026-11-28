# CBT App - Computer Based Test

Aplikasi Computer Based Test berbasis Rust dan PostgreSQL yang fleksibel untuk berbagai jenjang pendidikan (SD, SMP, SMA, Perguruan Tinggi) dan mendukung multi-sekolah dalam satu yayasan.

## Fitur Utama

1. **Multi-Tenant Architecture**: Mendukung banyak sekolah dalam satu instance aplikasi
2. **Flexible Education Levels**: SD, SMP, SMA, hingga Perguruan Tinggi
3. **Role-Based Access Control**: Admin, Guru, Siswa
4. **Test Management**: Pembuatan, penjadwalan, dan pelaksanaan ujian
5. **Question Bank**: Bank soal dengan kategori dan tingkat kesulitan
6. **Auto-Grading**: Penilaian otomatis untuk pilihan ganda
7. **Result Analytics**: Analisis hasil ujian per siswa, kelas, dan mata pelajaran

## Tech Stack

- Backend: Rust + Actix-web
- Database: PostgreSQL
- Frontend: HTML Templates + Vanilla JS
- Authentication: JWT

## Database Schema

```sql
-- Yayasan/Foundation
CREATE TABLE foundations (
    id SERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    address TEXT,
    phone VARCHAR(50),
    email VARCHAR(255),
    created_at TIMESTAMP DEFAULT NOW()
);

-- Sekolah
CREATE TABLE schools (
    id SERIAL PRIMARY KEY,
    foundation_id INTEGER REFERENCES foundations(id),
    name VARCHAR(255) NOT NULL,
    level VARCHAR(50) NOT NULL, -- SD, SMP, SMA, PT
    npsn VARCHAR(50),
    address TEXT,
    created_at TIMESTAMP DEFAULT NOW()
);

-- Users (Admin, Guru, Siswa)
CREATE TABLE users (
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
CREATE TABLE classes (
    id SERIAL PRIMARY KEY,
    school_id INTEGER REFERENCES schools(id),
    name VARCHAR(100) NOT NULL,
    grade VARCHAR(50) NOT NULL,
    academic_year VARCHAR(20) NOT NULL,
    teacher_id INTEGER REFERENCES users(id),
    created_at TIMESTAMP DEFAULT NOW()
);

-- Mata Pelajaran
CREATE TABLE subjects (
    id SERIAL PRIMARY KEY,
    school_id INTEGER REFERENCES schools(id),
    name VARCHAR(255) NOT NULL,
    code VARCHAR(50),
    created_at TIMESTAMP DEFAULT NOW()
);

-- Bank Soal
CREATE TABLE questions (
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
CREATE TABLE tests (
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
CREATE TABLE test_questions (
    id SERIAL PRIMARY KEY,
    test_id INTEGER REFERENCES tests(id) ON DELETE CASCADE,
    question_id INTEGER REFERENCES questions(id),
    order_number INTEGER NOT NULL,
    points INTEGER DEFAULT 10
);

-- Hasil Ujian
CREATE TABLE test_results (
    id SERIAL PRIMARY KEY,
    test_id INTEGER REFERENCES tests(id),
    student_id INTEGER REFERENCES users(id),
    answers JSONB, -- {"question_id": "answer", ...}
    score DECIMAL(5,2),
    started_at TIMESTAMP,
    submitted_at TIMESTAMP,
    is_completed BOOLEAN DEFAULT FALSE
);
```

## Setup & Installation

### Prerequisites
- Rust 1.70+
- PostgreSQL 14+
- Cargo

### Database Setup
```bash
createdb cbt_app
psql cbt_app < schema.sql
```

### Environment Variables
Create `.env` file:
```
DATABASE_URL=postgres://user:password@localhost/cbt_app
JWT_SECRET=your-secret-key-here
SERVER_HOST=0.0.0.0
SERVER_PORT=8080
```

### Run Application
```bash
cd cbt-app
cargo build --release
./target/release/cbt-app
```

## Usage Guide

### For Foundation Admins
1. Create schools under your foundation
2. Set up user accounts for teachers and students
3. Monitor test activities across all schools

### For Teachers
1. Create question bank entries by subject
2. Build tests from question pool
3. Schedule and publish tests
4. View analytics and results

### For Students
1. Login with provided credentials
2. View scheduled tests
3. Take tests within time window
4. Check scores after completion

## API Endpoints

### Authentication
- POST /api/auth/login
- POST /api/auth/register

### Schools
- GET /api/schools
- POST /api/schools
- PUT /api/schools/:id

### Tests
- GET /api/tests
- POST /api/tests
- GET /api/tests/:id
- POST /api/tests/:id/publish

### Questions
- GET /api/questions
- POST /api/questions
- PUT /api/questions/:id

### Results
- GET /api/results/:test_id
- POST /api/results/submit

## Security Features
- Password hashing with bcrypt
- JWT token authentication
- Role-based access control
- SQL injection prevention via parameterized queries
- XSS protection in templates

## License
MIT License
