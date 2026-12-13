# Upstream tracking (internal)
Copy of the upstream motion-graphics editor source (MIT OR Apache-2.0), rebranded. Not a git fork.
upstream_repo: storytold/effectcraft
base_commit: c365cc90
updated: 2026-12-12
Base release: v0.26.0 (nightly 20261212). Upstream at 2026-12-13 was at 416adf6 (15 commits newer: not merged yet).
Update: `tools/update-from-upstream.sh` (same flow as the video editor repo).
Then: grep for old names, push, wait for the Actions build, scan the wasm, copy to framebotai, deploy.
Keep LICENSE-*, NOTICE, OFL-* as they are.
