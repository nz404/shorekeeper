# Architecture

The application crate wires together configuration, persistence, integrations,
background jobs, and the Telegram and web interfaces.

```text
                         +--------------------+
                         |        app         |
                         +---------+----------+
                                   |
               +-------------------+-------------------+
               |                   |                   |
        +------v------+     +------v------+     +------v------+
        | sk-telegram |     |   sk-web    |     |  sk-jobs    |
        +------+------+     +------+------+     +------+------+
               |                   |                   |
               +-------------------+-------------------+
                                   |
                  +----------------+----------------+
                  |                |                |
           +------v------+  +------v------+  +------v------+
           |   sk-ai     |  |  sk-infra   |  |   sk-db     |
           +------+------+  +------+------+  +------+------+
                  |                |                |
                  +----------------+----------------+
                                   |
                             +-----v-----+
                             | sk-config |
                             +-----------+

       sk-charts is a standalone chart-generation crate in the workspace.
```

- `sk-config` owns shared configuration and validation primitives.
- `sk-db` owns MySQL schema setup, SQL, models, and repositories.
- `sk-infra` wraps external infrastructure integrations.
- `sk-ai` provides AI client and response/persona functionality.
- `sk-jobs` coordinates scheduled monitoring, reporting, and maintenance work.
- `sk-telegram` and `sk-web` are user-facing adapters over the lower-level crates.
- `app` constructs shared state and starts the services; `web-public/` remains at
  the project root for runtime static-file serving.
