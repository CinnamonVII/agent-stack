# agent-stack-gui

GUI native portable pour le repo [agent-stack](https://github.com/CinnamonVII/agent-stack),
dans `gui/`: ajouter des skills et des serveurs MCP depuis une URL GitHub,
installer dans tous les harnesses, synchroniser avec `origin/main`.
Trois actions, c'est tout.

## Workflow

1. **Ajouter** — colle une URL GitHub, Entrée ou bouton Ajouter. La GUI clone
   le repo en shallow dans un dossier temporaire, détecte automatiquement ce
   que c'est (skill, serveur MCP, ou les deux), cherche les dépendances, et
   écrit les entrées **en local seulement** dans `data/skills.lock.tsv` /
   `data/mcp.json`. Aucun commit, aucun push, aucune install.
2. **Installer** — lance `./install.sh` (skills + MCP dans Codex, OpenCode et
   Antigravity), puis `./verify.sh` si l'install réussit. Sortie streamée
   dans le journal. Une dépendance manquante donne un serveur écrit
   `disabled` avec la raison, pas une erreur (comportement d'`install.sh`).
3. **Sync** — `git fetch origin`, puis selon l'état par rapport à
   `origin/main`:
   - derrière seulement, fichiers gérés propres → `pull --ff-only`
   - devant, ou `data/`/`skills/` modifiés → commit auto
     (`agent-stack: sync via gui`, seuls `data/` et `skills/` sont stagés)
     puis `push origin main`. Les fichiers sales hors `data/`/`skills/` sont
     signalés, jamais commités.
   - divergé, ou derrière + modifications locales gérées → rien, explication
     dans le journal. Jamais de force, jamais de stash auto.

En dessous, les listes actuelles restent consultables: skills pinned +
bundled (retrait d'un pinned), serveurs MCP (toggle `enabled`, retrait),
avec compteurs et recherche. Le header montre le chemin du repo (éditable,
bouton Recharger) et l'état git (branche, dirty, ahead/behind).

## Détection

URL acceptées: `https://github.com/owner/repo[.git]`,
`.../tree/<ref>/<chemin>` (détection limitée au sous-dossier),
`git@github.com:owner/repo.git` (clone SSH, repos privés), et le raccourci
`owner/repo`. Le commit HEAD du clone sert de pin.

**Skills**: tous les `SKILL.md` trouvés (profondeur max 5, `node_modules`,
`target`, `vendor`, `.venv`… ignorés). Id depuis le frontmatter `name`
(sinon nom du dossier), sanitisé; entrée pinned `owner/repo`, commit HEAD,
chemin relatif (`.` = racine), licence détectée depuis `LICENSE*`
(MIT, Apache-2.0, GPL-3.0, BSD-2/3-Clause, ISC, MPL-2.0, sinon `unknown`).
Plusieurs skills: tous ajoutés; les doublons sont sautés et signalés.
Dépendances d'un skill (frontmatter `dependencies`/`requires`,
`requirements.txt`, `package.json`, `pyproject.toml` dans son dossier):
rapportées dans le journal, le format du lock n'a pas de champ pour les
stocker.

**Serveurs MCP**, par ordre de fiabilité:

| Signal | Résultat |
|---|---|
| `server.json` avec `packages[]` npm/pypi | local épinglé (`npx -y pkg@version` / `uvx pkg==version`); variables requises/secrètes → `requires: ["env:VAR"]`, défauts non secrets → `env` |
| `server.json` avec `remotes[]` seulement | serveur `remote` |
| `package.json` avec `@modelcontextprotocol/sdk`/`fastmcp`, ou name/keywords contenant `mcp` | local `npx -y <name>@<version>`, `requires: ["node"]` |
| `pyproject.toml` avec dépendance `mcp`/`fastmcp` | local `uvx <name>==<version>`, `requires: ["uv"]` |
| `Cargo.toml` (`rmcp`) / `go.mod` (`mcp-go`) | détecté mais **pas ajouté** (build local requis), expliqué dans le journal |
| README avec snippet `mcpServers`, `npx -y <pkg>` ou `uvx <pkg>` (et qui parle de serveur MCP) | local d'après le snippet/motif; noms de variables d'env seulement, jamais les valeurs |

En plus: les clés de `.env.example` (noms seulement) deviennent des
`requires: ["env:KEY"]`. Le nom du serveur est dérivé du package (scope et
suffixe `-mcp` retirés); doublon = sauté et signalé. La `note` contient la
description, la source `owner/repo@<sha court>` et les variables requises.
Les champs inconnus, `overrides` et l'ordre des clés de `mcp.json` sont
préservés.

Skill **et** MCP dans le même repo: les deux sont ajoutés. Ni l'un ni
l'autre: rien n'est écrit, le journal liste les signaux cherchés.

## Portabilité

- **Binaire unique autonome, zéro état**: aucune config écrite nulle part,
  aucun chemin en dur. Copie le binaire où tu veux (racine du repo, `gui/`,
  clé USB) et lance-le.
- **Repo auto-détecté** au lancement: remonte depuis le dossier de
  l'exécutable, puis depuis le dossier courant, en cherchant
  `data/skills.lock.tsv` + `data/mcp.json`; sinon `~/agent-stack`
  (`HOME` ou `USERPROFILE`). Le champ du header reste éditable.
- Temp via le dossier temporaire du système, nettoyé après chaque ajout.
- Prérequis externes: `git` dans le PATH (Ajouter/Sync); `bash`, `curl`,
  `tar`, `python3` pour Installer (via `install.sh`; sous Windows: WSL ou
  Git Bash).

Build portable local:

```sh
./build-portable.sh
# -> dist/agent-stack-gui-<os>-<arch>[.exe], taille affichée
```

Le workflow `.github/workflows/build-gui.yml` à la racine du repo construit
Linux/macOS/Windows en CI (sur push touchant `gui/**`, ou manuellement) et
upload les binaires portables en artifacts.

## Build et tests

```sh
cargo build --release
cargo run -- --selftest <copie-fixture-du-repo>   # jamais le vrai repo
cargo run -- --detect <dossier> <owner/repo> <sha> <repo-cible> [sous-dossier]
cargo run -- --add-url <url> <repo-cible>
```

Le selftest couvre: add/remove/toggle et préservation des champs, décision
Sync (up-to-date/pull/push/divergé/bloqué), parsing d'URL, et détection sur
fixtures locales (skill unique, multi-skills, MCP npm, MCP python,
`server.json` avec env, remote, skill+MCP, ni l'un ni l'autre, `rmcp`,
fallback README, doublons sautés).

Dépendances Rust: `eframe`/`egui` 0.29, `serde_json` (preserve_order).
`pyproject.toml` est parsé de façon ciblée, sans crate TOML: le besoin
(name/version/description/dependencies) est étroit et le binaire reste léger.
