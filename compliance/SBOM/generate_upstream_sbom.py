"""Generate a reproducible JSON inventory of upstream manifests cloned into .phase2-work/upstream."""

from __future__ import annotations

import json
import pathlib
import re
import subprocess
import tomllib
from datetime import datetime, timezone


def git_head(repo_dir: pathlib.Path) -> tuple[str, str]:
    sha = subprocess.check_output(["git", "-C", str(repo_dir), "rev-parse", "HEAD"], text=True).strip()
    branch = subprocess.check_output(["git", "-C", str(repo_dir), "rev-parse", "--abbrev-ref", "HEAD"], text=True).strip()
    return branch, sha


def parse_cargo_lock(lock_path: pathlib.Path) -> dict:
    data = tomllib.loads(lock_path.read_text(encoding="utf-8"))
    packages = data.get("package", [])
    summary = []
    for pkg in packages:
        summary.append({
            "name": pkg["name"],
            "version": pkg["version"],
            "source": pkg.get("source", "workspace-or-path"),
        })
    return {
        "total_packages": len(summary),
        "git_sourced_count": sum(1 for p in summary if str(p["source"]).startswith("git+")),
        "workspace_or_path_count": sum(1 for p in summary if p["source"] == "workspace-or-path"),
        "packages": summary,
    }


def parse_sunshine_cpm(lock_path: pathlib.Path) -> list[dict]:
    text = lock_path.read_text(encoding="utf-8")
    blocks = re.findall(r"CPMDeclarePackage\(([^)]+)\)", text, flags=re.DOTALL)
    deps = []
    for blk in blocks:
        name_m = re.search(r"NAME\s+(\S+)", blk)
        repo_m = re.search(r"GIT_REPOSITORY\s+(\S+)", blk)
        url_m = re.search(r"URL\s+(\S+)", blk)
        tag_m = re.search(r"GIT_TAG\s+(\S+)", blk)
        deps.append({
            "name": name_m.group(1) if name_m else blk.strip().splitlines()[0],
            "repository_or_url": (repo_m.group(1) if repo_m else (url_m.group(1) if url_m else "unknown")),
            "tag_or_ref_expr": tag_m.group(1) if tag_m else "see package-lock.cmake",
        })
    return deps


def parse_gradle_deps(gradle_path: pathlib.Path) -> list[str]:
    text = gradle_path.read_text(encoding="utf-8")
    return re.findall(r"(?:implementation|coreLibraryDesugaring)\s+['\"]([^'\"]+)['\"]", text)


def parse_gitmodules(gm_path: pathlib.Path) -> list[dict]:
    if not gm_path.exists():
        return []
    text = gm_path.read_text(encoding="utf-8")
    paths = re.findall(r"path\s*=\s*(.+)", text)
    urls = re.findall(r"url\s*=\s*(.+)", text)
    return [{"path": p.strip(), "url": u.strip()} for p, u in zip(paths, urls)]


def main() -> None:
    repo_root = pathlib.Path(__file__).resolve().parents[2]
    upstream_root = repo_root / ".phase2-work" / "upstream"
    if not upstream_root.exists():
        raise SystemExit("Missing .phase2-work/upstream directory. Clone upstream repos first.")

    inventory: dict = {
        "schema": "nexadesk-phase2-upstream-manifest-inventory-v1",
        "generated_utc": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "note": "Crate/package-level SPDX licenses require cargo-license / syft / build-env inspection in Phase 2 completion; fields here reflect directly parsed manifests only.",
        "upstreams": {},
    }

    cargo_targets = {
        "dollarkillerx/NexaDesk": "nexadesk-upstream",
        "rustdesk/rustdesk": "rustdesk",
        "rustdesk/rustdesk-server": "rustdesk-server",
    }
    for label, folder in cargo_targets.items():
        d = upstream_root / folder
        branch, sha = git_head(d)
        entry: dict = {
            "branch": branch,
            "commit_sha": sha,
            "cargo_lock": parse_cargo_lock(d / "Cargo.lock"),
        }
        vcpkg_file = d / "vcpkg.json"
        if vcpkg_file.exists():
            entry["vcpkg_json"] = json.loads(vcpkg_file.read_text(encoding="utf-8")).get("dependencies", [])
        inventory["upstreams"][label] = entry

    sun_dir = upstream_root / "sunshine"
    sun_branch, sun_sha = git_head(sun_dir)
    inventory["upstreams"]["SunshineStream/Sunshine"] = {
        "branch": sun_branch,
        "commit_sha": sun_sha,
        "cpm_package_lock": parse_sunshine_cpm(sun_dir / "package-lock.cmake"),
    }

    ma_dir = upstream_root / "moonlight-android"
    ma_branch, ma_sha = git_head(ma_dir)
    inventory["upstreams"]["moonlight-stream/moonlight-android"] = {
        "branch": ma_branch,
        "commit_sha": ma_sha,
        "gradle_dependencies": parse_gradle_deps(ma_dir / "app" / "build.gradle"),
        "submodules": parse_gitmodules(ma_dir / ".gitmodules"),
    }

    mq_dir = upstream_root / "moonlight-qt"
    mq_branch, mq_sha = git_head(mq_dir)
    inventory["upstreams"]["moonlight-stream/moonlight-qt"] = {
        "branch": mq_branch,
        "commit_sha": mq_sha,
        "submodules": parse_gitmodules(mq_dir / ".gitmodules"),
    }

    sdl_dir = upstream_root / "sdl"
    sdl_branch, sdl_sha = git_head(sdl_dir)
    cmake_text = (sdl_dir / "CMakeLists.txt").read_text(encoding="utf-8")
    ver_m = re.search(r'project\(SDL3\s+LANGUAGES\s+C\s+VERSION\s+"([^"]+)"', cmake_text)
    inventory["upstreams"]["libsdl-org/SDL"] = {
        "branch": sdl_branch,
        "commit_sha": sdl_sha,
        "cmake_project_version": ver_m.group(1) if ver_m else "unknown",
    }

    out_path = pathlib.Path(__file__).resolve().parent / "upstream-manifests-inventory.json"
    out_path.write_text(json.dumps(inventory, indent=2) + "\n", encoding="utf-8")
    print(f"Wrote {out_path.relative_to(repo_root)}")


if __name__ == "__main__":
    main()
