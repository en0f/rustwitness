CREATE TABLE IF NOT EXISTS results (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    url             TEXT NOT NULL,
    final_url       TEXT,
    response_code   INTEGER,
    response_reason TEXT,
    proto           TEXT,
    content_length  BIGINT,
    title           TEXT,
    perception_hash TEXT,
    screenshot_path TEXT,
    dom             TEXT,
    console_logs    TEXT,
    network_logs    TEXT,
    is_pdf          BOOLEAN NOT NULL DEFAULT 0,
    failed          BOOLEAN NOT NULL DEFAULT 0,
    failed_reason   TEXT,
    created_at      TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS headers (
    id        INTEGER PRIMARY KEY AUTOINCREMENT,
    result_id INTEGER NOT NULL REFERENCES results(id) ON DELETE CASCADE,
    key       TEXT NOT NULL,
    value     TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS tls_certificates (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    result_id     INTEGER NOT NULL REFERENCES results(id) ON DELETE CASCADE,
    subject_cn    TEXT,
    issuer_cn     TEXT,
    dns_names     TEXT,
    not_before    TIMESTAMP,
    not_after     TIMESTAMP,
    serial_number TEXT
);

CREATE TABLE IF NOT EXISTS technologies (
    id        INTEGER PRIMARY KEY AUTOINCREMENT,
    result_id INTEGER NOT NULL REFERENCES results(id) ON DELETE CASCADE,
    name      TEXT NOT NULL,
    version   TEXT,
    category  TEXT
);

CREATE INDEX IF NOT EXISTS idx_results_url ON results(url);
CREATE INDEX IF NOT EXISTS idx_results_phash ON results(perception_hash);
CREATE INDEX IF NOT EXISTS idx_results_code ON results(response_code);
CREATE INDEX IF NOT EXISTS idx_tech_name ON technologies(name);
