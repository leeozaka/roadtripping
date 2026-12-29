# Windows development setup

Run commands from the project root in a regular PowerShell session. Start with `.\setup.ps1` for an inventory. This is a preparation kit. No web or API processes are required for the database smoke test.

## First run

1. Review the project roles, upstream prompts and setup script. Run the following to initialize the local repo if absent, copy project tools, and attempt missing installations via WinGet. No remote, commit or global Codex setup is created.

   ```powershell
   .\setup.ps1 -InitGit -Activate -Install
   ```

2. Finish any installer prompts. For Rust on Windows install the **Desktop development with C++** workload in Visual Studio Build Tools with MSVC and a Windows SDK if absent. Follow [Rust for Windows](https://rust-lang.github.io/rustup/installation/windows-msvc.html). For Docker, check virtualization, WSL 2 and [Docker Desktop prerequisites](https://docs.docker.com/desktop/setup/install/windows-install/). Start Docker Desktop in Linux container mode. Restart Windows if required and reopen the terminal.
3. Verify the tools and start PostgreSQL.

   ```powershell
   .\setup.ps1
   rustup show
   rustup component add rustfmt clippy
   node --test scripts/project.test.mjs
   .\setup.ps1 -StartDb
   ```

4. Expect the role check to print roadtripping, rt_app and PostgreSQL 17. Check `docker compose ps` for a healthy service. Open a new trusted Codex session and run the [role exercise](agents.md). If automatic discovery is unavailable, AGENTS.md links directly to the originals.

If WinGet is unavailable use [Git](https://git-scm.com/downloads/win), [Node.js LTS with npm](https://nodejs.org/en/download), [rustup](https://rustup.rs/) and Docker Desktop directly. Target Node 24 LTS and stable Rust. For a fresh Rust installation with no active toolchain run `rustup default stable`. There is no need for a host PostgreSQL installation. Codex CLI is optional when using the desktop app.

## Working with the development database

- [Official PostgreSQL image](https://hub.docker.com/_/postgres), major 17 on Debian, named volume pgdata, loopback port 5433. `-StartDb` generates separate random secrets once in the ignored root .env. Existing .env files are preserved. Required variables are RT_APP_PASSWORD and RT_OWNER_PASSWORD. RT_DB_PORT is optional. Shell variables override the file, so check for stale exports when troubleshooting.
- The future API uses host 127.0.0.1, the chosen port, database roadtripping and role rt_app. Load only its credential into the API process. Keep rt_owner for local migrations. Never load the root .env into Astro, commit it, paste it into chat or print resolved Compose config. No tables are installed yet. Each migration grants explicit rights.
- `docker compose stop db` pauses it. Rerun `.\setup.ps1 -StartDb` to resume and test. `docker compose down` removes the container and network, preserving the named volume. Never use volume removal to resolve a login error. Recover original credentials or rotate the roles with an authenticated owner. Initialization scripts run only on a new volume.
- Port conflict? Change RT_DB_PORT in .env and restart with the setup command. For unhealthy status inspect `docker compose logs --tail 40 db` locally and redact before sharing. The health check tests an actual app login. The smoke test also rejects excessive privileges.
- If activation finds a changed local copy, compare it with tooling and merge intentionally. The script refuses to overwrite differing files. Re-run activation after reviewing updates. Keep changes in the tracked originals.

## Updating project skills

Run `.\setup.ps1 -Activate` from a regular PowerShell terminal at the project root and reopen the project. Check that the skill picker shows ponytail, frontend-design, no-ai-slop and ui-ux-pro-max. If the session cannot write to .agents, use the [tracked skills](../tooling/skills/) directly.

Use UI/UX Pro Max for design research alongside the [Roadtripping design guide](design.md). It searches local catalogs with Python 3 and no Python packages. Try a focused search from the project root:

```powershell
python -B .agents/skills/ui-ux-pro-max/scripts/search.py "dragging movements" --domain ux
```

The [skill reference](../tooling/skills/ui-ux-pro-max/references/quick-reference.md) also works without Python. Save generated design files only when requested.

To use the upstream `uipro` CLI, install the locked project tools from the root:

```powershell
npm ci --ignore-scripts
npm run uipro -- --help
npm run uipro -- init --help
```

The CLI manages skill files. Use `.\setup.ps1 -Activate` to install Roadtripping’s pinned copy. Run `uipro init`, `uipro update` and `uipro uninstall` in a separate checkout because they change skill files.
