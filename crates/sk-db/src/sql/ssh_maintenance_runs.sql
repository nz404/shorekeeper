CREATE TABLE IF NOT EXISTS ssh_maintenance_runs (
    id BIGINT AUTO_INCREMENT PRIMARY KEY,
    run_id CHAR(36) NOT NULL,
    alias VARCHAR(100) NOT NULL,
    status ENUM('queued','running','success','failed') NOT NULL DEFAULT 'queued',
    output MEDIUMTEXT,
    started_at DATETIME DEFAULT NULL,
    completed_at DATETIME DEFAULT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    INDEX idx_run_id (run_id),
    INDEX idx_created_at (created_at)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci
