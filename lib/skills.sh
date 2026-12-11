#!/usr/bin/env bash
# Skill installation: fetch pinned trees, apply fixups, write provenance, link.

install_skills() {
  local lock="$ROOT/data/skills.lock.tsv"
  local fixups="$ROOT/data/fixups.tsv"
  local tmp
  tmp="$(mktemp -d)"

  local installed=0 skipped=0 failed=0
  local id repo commit path license

  while IFS=$'\t' read -r id repo commit path license; do
    [[ -z "${id:-}" || "$id" == \#* ]] && continue

    local dest="$DATA_DIR/$id"
    if [[ -f "$dest/SKILL.md" && "$FORCE" != "1" ]]; then
      dim "  = $id (already installed)"
      skipped=$((skipped + 1))
      continue
    fi

    if [[ "$DRY_RUN" == "1" ]]; then
      info "  + $id  <- $repo@${commit:0:10}:$path"
      installed=$((installed + 1))
      continue
    fi

    local url="https://codeload.github.com/$repo/tar.gz/$commit"
    local tarball="$tmp/$id.tar.gz"
    if ! curl -fsSL --retry 3 --connect-timeout 15 "$url" -o "$tarball"; then
      warn "  x $id: download failed ($url)"
      failed=$((failed + 1))
      continue
    fi

    rm -rf "$tmp/x"; mkdir -p "$tmp/x"
    if ! tar -xzf "$tarball" -C "$tmp/x"; then
      warn "  x $id: extract failed"
      failed=$((failed + 1))
      continue
    fi

    # codeload roots the tree at <repo>-<sha>/; locate the skill subpath.
    local src
    if [[ "$path" == "." ]]; then
      src="$(find "$tmp/x" -mindepth 1 -maxdepth 1 -type d -print -quit)"
    else
      src="$(find "$tmp/x" -type d -path "*/$path" -print -quit)"
    fi
    if [[ -z "$src" || ! -f "$src/SKILL.md" ]]; then
      warn "  x $id: '$path' has no SKILL.md at commit ${commit:0:10}"
      failed=$((failed + 1))
      continue
    fi

    rm -rf "$dest"
    mkdir -p "$dest"
    cp -a "$src/." "$dest/"

    apply_fixups "$id" "$dest" "$fixups"
    write_provenance "$id" "$repo" "$commit" "$path" "$license" "$dest"
    ok "  + $id  ($repo@${commit:0:10})"
    installed=$((installed + 1))
  done < "$lock"

  if [[ -d "$ROOT/skills" ]]; then
    local src id dest
    for src in "$ROOT/skills"/*/; do
      src="${src%/}"; id="$(basename "$src")"
      [[ -f "$src/SKILL.md" ]] || continue
      dest="$DATA_DIR/$id"
      if [[ -f "$dest/SKILL.md" && "$FORCE" != "1" ]]; then
        dim "  = $id (already installed)"
        skipped=$((skipped + 1))
        continue
      fi
      if [[ "$DRY_RUN" == "1" ]]; then
        info "  + $id  <- local:skills/$id"
        installed=$((installed + 1))
        continue
      fi
      rm -rf "$dest"
      mkdir -p "$dest"
      cp -a "$src/." "$dest/"
      write_local_provenance "$id" "$dest"
      ok "  + $id  (local:skills/$id)"
      installed=$((installed + 1))
    done
  fi

  log ""
  log "skills: $installed installed, $skipped already present, $failed failed"
  rm -rf "$tmp"

  if [[ "$DRY_RUN" != "1" ]]; then
    # Repository-maintained skills are versioned with this checkout.
    local bundled name
    for bundled in "$ROOT"/skills/*/; do
      [[ -f "$bundled/SKILL.md" ]] || continue
      name="$(basename "$bundled")"
      mkdir -p "$DATA_DIR/$name"
      cp -a "$bundled/." "$DATA_DIR/$name/" || return 1
    done
    link_skills
  else
    local bundled
    for bundled in "$ROOT"/skills/*/; do
      [[ -f "$bundled/SKILL.md" ]] || continue
      info "  + bundled $(basename "$bundled") <- $bundled"
    done
  fi

  [[ "$failed" == "0" ]] || return 1
}

write_local_provenance() {
  local id="$1" dest="$2"
  cat > "$dest/PROVENANCE.md" <<EOF
# PROVENANCE — $id

| field | value |
|---|---|
| Source | Local bundled skill in \`skills/$id\` |
| Installed | $(date -u +%Y-%m-%d) |
| Installed by | https://github.com/${REPO_SLUG:-CinnamonVII/agent-stack} |

Update: edit \`skills/$id/\`, then run \`install.sh --skills --force\`.
EOF
}

apply_fixups() {
  local id="$1" dest="$2" fixups="$3"
  [[ -f "$fixups" ]] || return 0
  python3 - "$id" "$dest" "$fixups" <<'PY'
import os, sys
skill_id, dest, fixups = sys.argv[1], sys.argv[2], sys.argv[3]
for line in open(fixups, encoding="utf-8"):
    if not line.strip() or line.startswith("#"):
        continue
    parts = line.rstrip("\n").split("\t")
    if len(parts) != 3 or parts[0] != skill_id:
        continue
    find, repl = parts[1], parts[2]
    for root, _dirs, files in os.walk(dest):
        for f in files:
            if not f.endswith((".md", ".yaml", ".yml", ".json", ".py", ".sh")):
                continue
            p = os.path.join(root, f)
            with open(p, encoding="utf-8", errors="ignore") as fh:
                text = fh.read()
            if find in text:
                with open(p, "w", encoding="utf-8") as fh:
                    fh.write(text.replace(find, repl))
PY
}

write_provenance() {
  local id="$1" repo="$2" commit="$3" path="$4" license="$5" dest="$6"
  cat > "$dest/PROVENANCE.md" <<EOF
# PROVENANCE — $id

| field | value |
|---|---|
| Upstream | https://github.com/$repo |
| Commit | \`$commit\` |
| Path in repo | \`$path\` |
| License | $license |
| Installed | $(date -u +%Y-%m-%d) |
| Installed by | https://github.com/${REPO_SLUG:-CinnamonVII/agent-stack} |

Body is upstream's, except literal path fixes listed in \`data/fixups.tsv\`
(applied only where the upstream file hardcodes a path that does not resolve
outside its own plugin tree).

Update: change the commit in \`data/skills.lock.tsv\`, then
\`install.sh --skills --force\`.
EOF
}

link_skills() {
  local targets=()
  [[ "${TARGET_CODEX:-1}" == "1" ]] && targets+=("$CODEX_HOME/skills")
  [[ "${TARGET_OPENCODE:-1}" == "1" ]] && targets+=("$OPENCODE_DIR/skills")
  [[ "${TARGET_AGY:-1}" == "1" ]] && targets+=("$AGY_CONFIG_DIR/skills")
  local linked=0

  local dir name
  for dir in "$DATA_DIR"/*/; do
    dir="${dir%/}"; name="$(basename "$dir")"
    [[ "$name" == .* ]] && continue
    [[ -f "$dir/SKILL.md" ]] || continue
    for t in "${targets[@]}"; do
      mkdir -p "$t"
      local link="$t/$name"
      if [[ -L "$link" ]]; then
        ln -sfn "$dir" "$link"
      elif [[ -e "$link" ]]; then
        warn "  $link exists and is not a symlink — left alone"
        continue
      else
        ln -s "$dir" "$link"
      fi
      linked=$((linked + 1))
    done
  done
  log "linked $linked skill entries into ${targets[*]}"
}
