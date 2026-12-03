UPDATE proxmox_clusters
SET token_secret = secret
WHERE token_secret = '' OR token_secret IS NULL
