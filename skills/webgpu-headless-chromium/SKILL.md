---
name: webgpu-headless-chromium
description: >-
  Run and debug headless WebGPU compute shaders in Chromium on Linux (including
  AMD RADV/Vulkan integrated GPUs). Use when writing WebGPU benchmarks,
  headless GPU tests, or WGSL compute dispatches in Node/Playwright.
---

# Headless WebGPU in Chromium (Linux / Vulkan)

## 1. Locate Playwright Chromium Binary
Check the exact executable directory inside `~/.cache/ms-playwright/` before spawning (modern builds use `chrome-linux64/chrome`, not `chrome-linux/chrome`):

```bash
ls -d ~/.cache/ms-playwright/chromium-*/chrome-linux*/chrome
```

## 2. Required Launch Flags (RADV / Vulkan)
Spawn Chromium via `http://127.0.0.1:<port>/` (avoid `file://`) with:

```text
--headless=new
--no-sandbox
--enable-unsafe-webgpu
--ignore-gpu-blocklist
--use-gl=angle
--use-angle=vulkan
--enable-features=Vulkan
```

Verify `adapter.info` reports the expected hardware vendor/arch (e.g., `vendor: "amd", arch: "rdna-2"`) rather than a software fallback.

## 3. Mandatory WebGPU Guardrails
- **Always attach `uncapturederror`:** WebGPU validation and dispatch errors do not reject `queue.onSubmittedWorkDone()` or `mapAsync()`, causing shaders to silently skip and return zeros. Always capture:
  ```js
  const errors = [];
  device.addEventListener("uncapturederror", (e) => errors.push(e.error.message));
  ```
- **Respect `maxComputeWorkgroupsPerDimension` (65,535):** Never compute a 1D `dispatchWorkgroups(ceil(N / workgroupSize))` that exceeds `device.limits.maxComputeWorkgroupsPerDimension` (default `65535`). Use `@workgroup_size(256)` for up to ~16.7M threads, or split into a 2D `(wx, wy)` grid and guard linear index bounds in WGSL.
