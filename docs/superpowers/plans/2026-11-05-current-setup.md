# Current Setup Sync Implementation Plan

> Execute in this session as requested by the user; review with the requesting-code-review skill before publishing.

**Goal:** Reproduce the current 13 shared skills and configured MCPs, delete the custom revision-sheet skill, and publish the sync.

**Architecture:** Keep the pinned skill manifest. Extend the portable MCP catalog with per-agent overrides and the local Roblox launcher; preserve existing configuration and credentials.

**Tech Stack:** Bash, Python standard library, TOML, JSONC.

**Spec:** User request: sync the repository to this machine, excluding and deleting the custom skill.

## Global Constraints

- Preserve existing local settings and upstream skill pins; omit secrets and plugin-managed skills.
- Keep missing local dependencies disabled and preserve per-agent enabled states and tool approval settings.
- Delete only the named custom skill, keeping source documents and attachments elsewhere intact.

## Review Focus

- Codex and OpenCode have different Ghidra defaults.
- Roblox may already exist directly under mcp alongside the nested servers object.
- Remote disabled flags must survive rendering.
- Missing helper or app binaries must disable their MCPs.
- Installation in an isolated home must not modify the real configuration.

## Tasks

- [x] Update the catalog, renderer and Roblox helper installation; test fresh rendering, existing entries, disabled defaults, overrides and removal without network.
- [x] Update verification and documentation; verify installed skill pins and compare rendered configurations against the current setup.
- [x] Delete the custom skill and complete the final code review. Publication follows with a reviewed commit, push and remote SHA check.
