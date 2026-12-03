CREATE TABLE IF NOT EXISTS ssh_audit_logs (
    id BIGINT AUTO_INCREMENT PRIMARY KEY,
    user_id VARCHAR(64) NOT NULL,
    channel ENUM('telegram', 'web') NOT NULL,
    alias VARCHAR(100) NOT NULL,
    command TEXT NOT NULL,
    status ENUM('allowed', 'blocked', 'failed', 'completed') NOT NULL,
    output_bytes INT DEFAULT 0,
    executed_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4
