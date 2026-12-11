---
name: study-pipeline-qa
description: Validate study-platform Rust crates, native/WASM pipeline, Notion sync and revision exports. Also covers study-rust-pipeline.
---

Start with README.md, docs/ARCHITECTURE.md, docs/SECURITY.md, docs/VALIDATION.md and docs/NOTION_SETUP.md in the actual checkout. The inspected workspace has crates/domain, engine, server and ui (Rust edition 2024); rediscover if it changes.

Run cargo test --locked -p study-domain; cargo test --locked -p study-engine --test pipeline; cargo test --locked -p study-engine --lib connectors; cargo test --locked -p study-server --test api; cargo check --locked -p study-ui --target wasm32-unknown-unknown. Include native cargo check --locked -p study-ui. Use the features supported by each crate; do not assume all-features is valid or that native tests run in a WASM browser.

Exercise demo and export with an isolated STUDY_STATE temporary directory via cargo run --locked -p study-engine -- demo, then export. Demo is deterministic extraction, not evidence of an AI API integration. Validate generated questions against schemas, provenance and human-review state; inspect preserved human edits and schema-drift behavior. Render exported PDFs and visually inspect page images. Typst produces fiche.pdf; .tex is an alternative, not PDF evidence. Native Notion PDF export requires its own visual validation.

Use synthetic fixtures for normal verification. Existing config allowlists govern private source/destination access. Creating new sync jobs, selecting new private pages, publishing or invoking paid generation requires task authorization; installing this skill supplies none. Private content must not enter static/PWA assets or service-worker caches. Without credentials, report connector tests separately from live sync. Never start the manual full cloud pipeline merely to validate a local code change.
