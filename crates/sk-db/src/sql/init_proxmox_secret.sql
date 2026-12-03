UPDATE proxmox_clusters
SET secret = token_secret
WHERE secret = '' OR secret IS NULL
