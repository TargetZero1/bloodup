import * as cache from "@actions/cache";
import * as core from "@actions/core";
import * as tc from "@actions/tool-cache";
import * as crypto from "node:crypto";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";

import { computeCacheKey, resolveCachePaths, shouldEnableCache } from "./cache";
import { restoreWindowsProofMtimes } from "./proof_mtimes";
import {
  DEFAULT_RELEASE_BASE,
  TOOL_CATALOG,
  detectRunnerTarget,
  parseAnomalyManifest,
  resolveBloodDownload,
  fetchTextHttps,
  type RunnerTarget,
} from "./resolve";
import { bloodBinaryPath, validateToolchainDir } from "./verify";

function computeFileSha256(filePath: string): string {
  const hash = crypto.createHash("sha256");
  const fd = fs.openSync(filePath, "r");
  const buf = Buffer.allocUnsafe(64 * 1024);
  try {
    let bytesRead = 0;
    while ((bytesRead = fs.readSync(fd, buf, 0, buf.length, null)) > 0) {
      hash.update(buf.subarray(0, bytesRead));
    }
  } finally {
    fs.closeSync(fd);
  }
  return hash.digest("hex").toLowerCase();
}

function collapseSingleTopDir(extractedDir: string): string {
  const entries = fs.readdirSync(extractedDir, { withFileTypes: true });
  if (entries.length === 1 && entries[0].isDirectory()) {
    const child = path.join(extractedDir, entries[0].name);
    if (
      fs.existsSync(path.join(child, "blood")) ||
      fs.existsSync(path.join(child, "bin", "blood.exe"))
    ) {
      return child;
    }
  }
  return extractedDir;
}

function clearGroupOtherWriteBits(dir: string): void {
  if (process.platform === "win32") return;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    const stat = fs.lstatSync(full);
    if (stat.isSymbolicLink()) continue;
    const safeMode = stat.mode & 0o7755;
    if (safeMode !== (stat.mode & 0o7777)) {
      fs.chmodSync(full, safeMode);
    }
    if (entry.isDirectory()) {
      clearGroupOtherWriteBits(full);
    }
  }
}

async function installExtraTool(
  name: string,
  target: RunnerTarget,
  binDir: string,
  token: string
): Promise<void> {
  const base = process.env.BLOOD_RELEASE_URL || DEFAULT_RELEASE_BASE;
  const manifestUrl = `${base.replace(/\/+$/, "")}/release/${name}/cli/stable.json`;
  const json = await fetchTextHttps(manifestUrl, token);
  const resolved = parseAnomalyManifest(json, target.anomalyKey, base);
  const downloaded = await tc.downloadTool(resolved.url);
  const actualSha = computeFileSha256(downloaded);
  if (actualSha !== resolved.sha256) {
    throw new Error(`SHA-256 mismatch for ${name}: expected ${resolved.sha256}, got ${actualSha}`);
  }

  fs.mkdirSync(binDir, { recursive: true });
  if (resolved.url.endsWith(".zip")) {
    const out = await tc.extractZip(downloaded);
    const exeName = target.isWindows ? `${name}.exe` : name;
    const src = path.join(out, exeName);
    if (fs.existsSync(src)) {
      fs.copyFileSync(src, path.join(binDir, exeName));
    }
  } else if (resolved.url.endsWith(".tar.gz")) {
    const out = await tc.extractTar(downloaded);
    const src = path.join(out, name);
    if (fs.existsSync(src)) {
      const dst = path.join(binDir, name);
      fs.copyFileSync(src, dst);
      if (!target.isWindows) fs.chmodSync(dst, 0o755);
    }
  } else {
    const exeName = target.isWindows ? `${name}.exe` : name;
    const dst = path.join(binDir, exeName);
    fs.copyFileSync(downloaded, dst);
    if (!target.isWindows) fs.chmodSync(dst, 0o755);
  }
  core.info(`Installed ${name} ${resolved.version}`);
}

async function run(): Promise<void> {
  const versionInput = core.getInput("version") || "auto";
  const workingDir = path.resolve(core.getInput("working-directory") || ".");
  const installThorn = core.getBooleanInput("thorn");
  const toolsRaw = core.getInput("tools") || "";
  const enableCacheMode = core.getInput("enable-cache") || "auto";
  const cacheObjects = core.getBooleanInput("cache-objects");
  const cacheBloodDb = core.getBooleanInput("cache-blood-db");
  const addMatchers = core.getBooleanInput("add-problem-matchers");
  const bloodCpu = core.getInput("blood-cpu").trim();
  const githubToken = core.getInput("github-token").trim();

  const target = detectRunnerTarget(process.platform, process.arch);
  const download = await resolveBloodDownload(versionInput, workingDir, target, githubToken);
  core.info(`Resolved Blood ${download.version} (${target.anomalyKey})`);

  let toolDir = tc.find("blood", download.version, target.anomalyKey);
  if (toolDir) {
    const check = validateToolchainDir(toolDir, download.version, target.isWindows, download.sha256);
    if (!check.ok) {
      core.warning(`Cached Blood ${download.version} failed validation (${check.reason}); re-downloading.`);
      toolDir = "";
    } else {
      core.info(`Reusing validated cached Blood ${download.version} at ${toolDir}`);
    }
  }

  if (!toolDir) {
    const archivePath = await tc.downloadTool(download.url);
    const actualSha = computeFileSha256(archivePath);
    if (actualSha !== download.sha256) {
      throw new Error(
        `SHA-256 mismatch for ${download.archiveName}: expected ${download.sha256}, got ${actualSha}`
      );
    }
    const extracted = target.isWindows
      ? await tc.extractZip(archivePath)
      : await tc.extractTar(archivePath);
    const contentRoot = collapseSingleTopDir(extracted);
    if (target.isWindows) {
      const restored = restoreWindowsProofMtimes(contentRoot);
      if (restored > 0) {
        core.info(`Restored ${restored} Windows proof timestamps from .blood-proof-mtimes`);
      }
    } else {
      clearGroupOtherWriteBits(contentRoot);
    }
    fs.writeFileSync(path.join(contentRoot, ".source-repo"), download.sourceRepo);
    fs.writeFileSync(path.join(contentRoot, ".archive-sha256"), actualSha);

    const check = validateToolchainDir(contentRoot, download.version, target.isWindows, actualSha);
    if (!check.ok) {
      throw new Error(`Extracted Blood ${download.version} failed validation: ${check.reason}`);
    }
    toolDir = await tc.cacheDir(contentRoot, "blood", download.version, target.anomalyKey);
  }

  const bloodBinDir = path.dirname(bloodBinaryPath(toolDir, target.isWindows));
  core.addPath(bloodBinDir);
  if (bloodCpu.length > 0) {
    core.exportVariable("BLOOD_CPU", bloodCpu);
  }

  // Install optional thorn & first-party CLI tools.
  const requestedTools = new Set<string>();
  if (installThorn) requestedTools.add("thorn");
  for (const part of toolsRaw.split(/[,\s]+/).map((s) => s.trim().toLowerCase()).filter(Boolean)) {
    if (part === "all") {
      for (const t of TOOL_CATALOG) requestedTools.add(t);
    } else if (TOOL_CATALOG.has(part)) {
      requestedTools.add(part);
    } else {
      core.warning(`Ignoring unknown Blood CLI tool '${part}'`);
    }
  }
  if (requestedTools.size > 0) {
    const toolsBinDir = path.join(os.homedir(), ".bloodup", "bin");
    for (const name of requestedTools) {
      await installExtraTool(name, target, toolsBinDir, githubToken);
    }
    core.addPath(toolsBinDir);
  }

  // Register Blood compiler problem matcher.
  if (addMatchers) {
    const matcherPath = path.resolve(__dirname, "..", ".github", "blood-problem-matcher.json");
    if (fs.existsSync(matcherPath)) {
      core.info(`::add-matcher::${matcherPath}`);
    }
  }

  // Restore Blood's real v1/pkgs cache (+ optional objs/ and BLOOD_DB).
  const cachePolicy = shouldEnableCache(enableCacheMode, process.env.GITHUB_EVENT_NAME || "");
  let cacheHit = false;
  if (cachePolicy.restore) {
    const cachePaths = resolveCachePaths(process.platform, process.env, os.homedir());
    const dirsToCache = [cachePaths.pkgsDir];
    if (cacheObjects) dirsToCache.push(cachePaths.objsDir);
    if (cacheBloodDb) {
      dirsToCache.push(cachePaths.bloodDbDir);
      core.exportVariable("BLOOD_DB", cachePaths.bloodDbDir);
    }
    const { primaryKey, restoreKeys } = computeCacheKey(
      process.platform,
      process.arch,
      download.version,
      workingDir,
      cacheObjects,
      cacheBloodDb
    );
    const matched = await cache.restoreCache(dirsToCache, primaryKey, restoreKeys);
    cacheHit = matched === primaryKey;
    core.info(matched ? `Restored cache key: ${matched}` : "No matching Blood cache found");
    core.saveState("bloodup_cache_key", primaryKey);
    core.saveState("bloodup_cache_paths", JSON.stringify(dirsToCache));
    core.saveState("bloodup_cache_hit", cacheHit ? "true" : "false");
    core.saveState("bloodup_cache_save", cachePolicy.save ? "true" : "false");
  }

  core.setOutput("blood-version", download.version);
  core.setOutput("blood-path", bloodBinDir);
  core.setOutput("cache-hit", cacheHit ? "true" : "false");
}

run().catch((err) => {
  core.setFailed(err instanceof Error ? err.message : String(err));
});
