UPDATE ssh_maintenance_config
SET last_run_at = NOW()
WHERE enabled = 1 AND last_run_at IS NULL
