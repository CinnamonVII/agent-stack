---
name: spade-db-deployment-debug
description: Diagnose Spade-Bot PostgreSQL, Discord and Railway failures using read-only evidence and secret-free logs.
---

Read README.md, package.json, railway.toml, src/db/schema.js, database.js and the relevant tests/db files in the checkout. Inspect code before executing check_schema.js or database.js: startup and schema modules can write or migrate the database.

Use a dedicated read-only database role and explicit access_mode: ro MCP profile. Inspect schema, constraints, query plans and bounded rows; do not execute migrations, DDL, COPY, EXPLAIN ANALYZE or application startup against production just to diagnose. EXPLAIN without ANALYZE avoids running the statement. Verify parameterized queries, transaction boundaries, economy transfer atomicity and retry/idempotency behavior for the reported issue.

For Railway select the intended project, service and environment before reading deployment status or logs. Correlate deploy commit, timestamps and error path. Redact tokens, connection strings and private Discord/user data. Do not dump environment variables. Read-only diagnosis does not authorize deployment, restart, env changes or Discord messages.

Run affected Jest tests with isolated/mocked database and Discord boundaries, then the appropriate repository checks. Clearly separate mocked DB tests, live read-only queries and actual deployment validation. Report credential or service availability gaps without inventing success.
