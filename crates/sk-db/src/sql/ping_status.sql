CREATE TABLE IF NOT EXISTS ping_status (
    id INT AUTO_INCREMENT PRIMARY KEY,
    target_id INT NOT NULL,
    is_up TINYINT NOT NULL,
    latency_ms INT DEFAULT NULL,
    checked_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    INDEX idx_target (target_id),
    INDEX idx_checked (checked_at)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4
