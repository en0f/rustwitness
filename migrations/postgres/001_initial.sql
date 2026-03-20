CREATE TABLE IF NOT EXISTS results (
    id              BIGSERIAL PRIMARY KEY,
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
    is_pdf          BOOLEAN NOT NULL DEFAULT false,
    failed          BOOLEAN NOT NULL DEFAULT false,
    failed_reason   TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS headers (
    id        BIGSERIAL PRIMARY KEY,
    result_id BIGINT NOT NULL REFERENCES results(id) ON DELETE CASCADE,
    key       TEXT NOT NULL,
    value     TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS tls_certificates (
    id            BIGSERIAL PRIMARY KEY,
    result_id     BIGINT NOT NULL REFERENCES results(id) ON DELETE CASCADE,
    subject_cn    TEXT,
    issuer_cn     TEXT,
    dns_names     TEXT,
    not_before    TIMESTAMPTZ,
    not_after     TIMESTAMPTZ,
    serial_number TEXT
);

CREATE TABLE IF NOT EXISTS technologies (
    id        BIGSERIAL PRIMARY KEY,
    result_id BIGINT NOT NULL REFERENCES results(id) ON DELETE CASCADE,
    name      TEXT NOT NULL,
    version   TEXT,
    category  TEXT
);

CREATE INDEX IF NOT EXISTS idx_results_url ON results(url);
CREATE INDEX IF NOT EXISTS idx_results_phash ON results(perception_hash);
CREATE INDEX IF NOT EXISTS idx_results_code ON results(response_code);
CREATE INDEX IF NOT EXISTS idx_tech_name ON technologies(name);
