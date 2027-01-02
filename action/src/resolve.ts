import * as fs from "node:fs";
import * as path from "node:path";

export type RunnerTarget = {
  anomalyKey: "linux-x64" | "linux-arm64" | "macos-arm64" | "windows-x64";
  githubTriple: "linux-x86_64" | "linux-arm64" | "macos-arm64" | "windows-x86_64";
  archiveExt: "tar.gz" | "zip";
  isWindows: boolean;
};

export type ResolvedDownload = {
  version: string;
  url: string;
  sha256: string;
  archiveName: string;
  sourceRepo: string;
};

export const DEFAULT_RELEASE_BASE = "https://anoma.ly";
export const MAX_CHECKSUM_BYTES = 1024 * 1024;
export const TOOL_CATALOG = new Set([
  "thorn",
  "bgrep",
  "bfd",
  "bdu",
  "bjq",
  "bawk",
  "bpm",
  "bcsv",
  "bdiff",
  "bsort",
  "btoml",
  "blood-tools",
  "bbat",
  "bbench",
  "bfzf",
  "blood-loc",
  "blood-sd",
  "bmd",
  "bsed",
  "bwc",
]);

export function detectRunnerTarget(platform: string, arch: string): RunnerTarget {
  if (platform === "linux" && arch === "x64") {
    return {
      anomalyKey: "linux-x64",
      githubTriple: "linux-x86_64",
      archiveExt: "tar.gz",
      isWindows: false,
    };
  }
  if (platform === "linux" && arch === "arm64") {
    return {
      anomalyKey: "linux-arm64",
      githubTriple: "linux-arm64",
      archiveExt: "tar.gz",
      isWindows: false,
    };
  }
  if (platform === "darwin" && arch === "arm64") {
    return {
      anomalyKey: "macos-arm64",
      githubTriple: "macos-arm64",
      archiveExt: "tar.gz",
      isWindows: false,
    };
  }
  if (platform === "win32" && arch === "x64") {
    return {
      anomalyKey: "windows-x64",
      githubTriple: "windows-x86_64",
      archiveExt: "zip",
      isWindows: true,
    };
  }
  throw new Error(
    `Unsupported runner target '${platform}-${arch}'. Prebuilt Blood releases exist for linux-x64, linux-arm64, macos-arm64, and windows-x64.`
  );
}

export function parseStrictVersion(raw: string): string | null {
  const trimmed = raw.trim();
  const stripped = trimmed.startsWith("v") ? trimmed.slice(1) : trimmed;
  const parts = stripped.split(".");
  if (parts.length !== 3) return null;
  for (const part of parts) {
    if (!/^\d+$/.test(part)) return null;
    if (part.length > 1 && part.startsWith("0")) return null;
  }
  return stripped;
}

function stripLineComments(text: string): string {
  const lines = text.split(/\r?\n/);
  const out: string[] = [];
  for (const line of lines) {
    let inString = false;
    let escaped = false;
    let cleaned = "";
    for (let i = 0; i < line.length; i++) {
      const ch = line[i];
      if (inString) {
        cleaned += ch;
        if (escaped) {
          escaped = false;
        } else if (ch === "\\") {
          escaped = true;
        } else if (ch === '"') {
          inString = false;
        }
      } else if (ch === '"') {
        inString = true;
        cleaned += ch;
      } else if (ch === "/" && line[i + 1] === "/") {
        break;
      } else {
        cleaned += ch;
      }
    }
    out.push(cleaned);
  }
  return out.join("\n");
}

export function parseBloodToolchainPin(text: string): string | null {
  const stripped = stripLineComments(text);
  let depth = 0;
  let inString = false;
  let escaped = false;

  for (let i = 0; i < stripped.length; i++) {
    const ch = stripped[i];
    if (inString) {
      if (escaped) {
        escaped = false;
      } else if (ch === "\\") {
        escaped = true;
      } else if (ch === '"') {
        inString = false;
      }
      continue;
    }
    if (ch === '"') {
      inString = true;
      continue;
    }
    if (ch === "{") {
      depth++;
      continue;
    }
    if (ch === "}") {
      depth = Math.max(0, depth - 1);
      continue;
    }
    if (ch === "t" && depth === 1) {
      const prev = i === 0 ? "" : stripped[i - 1];
      if (/[A-Za-z0-9_]/.test(prev)) continue;
      const m = /^toolchain(?![A-Za-z0-9_])\s*:\s*"([^"]+)"/.exec(stripped.slice(i));
      if (m) {
        return parseStrictVersion(m[1]);
      }
    }
  }
  return null;
}

export function findToolchainPin(startDir: string): { version: string; source: string } | null {
  let current = path.resolve(startDir);
  while (true) {
    for (const manifest of ["workspace.blood", "package.blood"]) {
      const candidate = path.join(current, manifest);
      if (fs.existsSync(candidate) && fs.statSync(candidate).isFile()) {
        const pin = parseBloodToolchainPin(fs.readFileSync(candidate, "utf8"));
        if (pin) return { version: pin, source: candidate };
      }
    }
    const dot = path.join(current, ".blood-version");
    if (fs.existsSync(dot) && fs.statSync(dot).isFile()) {
      const lines = fs.readFileSync(dot, "utf8").split(/\r?\n/);
      const first = lines.map((l) => l.trim()).find((l) => l.length > 0 && !l.startsWith("#"));
      if (first) {
        const pin = parseStrictVersion(first);
        if (pin) return { version: pin, source: dot };
      }
    }
    const parent = path.dirname(current);
    if (parent === current) return null;
    current = parent;
  }
}

export function parseChecksumList(text: string): Map<string, string> {
  if (Buffer.byteLength(text, "utf8") > MAX_CHECKSUM_BYTES) {
    throw new Error("Checksum file exceeds 1 MiB limit");
  }
  const entries = new Map<string, string>();
  const lines = text.split(/\r?\n/);
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    if (line.trim().length === 0) continue;
    if (line.length < 67) {
      throw new Error(`Invalid checksum line ${i + 1}: too short`);
    }
    const hash = line.slice(0, 64);
    if (!/^[0-9a-fA-F]{64}$/.test(hash)) {
      throw new Error(`Invalid checksum line ${i + 1}: invalid SHA-256 hex digest`);
    }
    const rest = line.slice(64);
    let rawName: string;
    if (rest.startsWith("  ") || rest.startsWith(" *")) {
      rawName = rest.slice(2).trim();
    } else {
      throw new Error(`Invalid checksum line ${i + 1}: expected two spaces or ' *' separator`);
    }
    if (!rawName || rawName.includes("\0")) {
      throw new Error(`Invalid checksum line ${i + 1}: empty or invalid filename`);
    }
    const normalizedName = rawName.startsWith("./") ? rawName.slice(2) : rawName;
    const lowerHash = hash.toLowerCase();
    const existing = entries.get(normalizedName);
    if (existing && existing !== lowerHash) {
      throw new Error(`Conflicting checksum entries for ${normalizedName}`);
    }
    entries.set(normalizedName, lowerHash);
  }
  if (entries.size === 0) {
    throw new Error("Checksum file contained no valid entries");
  }
  return entries;
}

export type AnomalyManifest = {
  schema: number;
  app: string;
  release: {
    version: string;
    targets: Record<string, { url: string; size?: number; sha256: string }>;
    revoked_versions?: string[];
  };
};

export function parseAnomalyManifest(
  jsonText: string,
  targetKey: string,
  baseUrl: string = DEFAULT_RELEASE_BASE
): { version: string; url: string; sha256: string } {
  const data = JSON.parse(jsonText) as AnomalyManifest;
  if (data.schema !== 1 || !data.release || !data.release.version) {
    throw new Error(`Unsupported or malformed release manifest schema: ${String(data.schema)}`);
  }
  const version = parseStrictVersion(data.release.version);
  if (!version) {
    throw new Error(`Invalid version in release manifest: ${data.release.version}`);
  }
  const revoked = (data.release.revoked_versions ?? []).map((v) => v.trim().replace(/^v/, ""));
  if (revoked.includes(version)) {
    throw new Error(`Release version ${version} has been revoked upstream`);
  }
  const entry = data.release.targets?.[targetKey];
  if (!entry || !entry.url || !entry.sha256) {
    throw new Error(`Release manifest has no artifact for target '${targetKey}'`);
  }
  const cleanBase = baseUrl.replace(/\/+$/, "");
  const url = entry.url.startsWith("https://")
    ? entry.url
    : `${cleanBase}/${entry.url.replace(/^\/+/, "")}`;
  if (!url.startsWith("https://")) {
    throw new Error(`Refusing non-HTTPS artifact URL: ${url}`);
  }
  return { version, url, sha256: entry.sha256.toLowerCase() };
}

export async function fetchTextHttps(url: string, githubToken?: string): Promise<string> {
  if (!url.startsWith("https://")) {
    throw new Error(`Refusing non-HTTPS URL: ${url}`);
  }
  const headers: Record<string, string> = { "User-Agent": "bloodup-action/1.1.1" };
  if (
    githubToken &&
    (url.startsWith("https://api.github.com/") || url.startsWith("https://github.com/"))
  ) {
    headers["Authorization"] = `Bearer ${githubToken}`;
  }
  const res = await fetch(url, { headers });
  if (!res.ok) {
    throw new Error(`HTTP ${res.status} fetching ${url}`);
  }
  return res.text();
}

export async function resolveBloodDownload(
  versionInput: string,
  workingDir: string,
  target: RunnerTarget,
  githubToken?: string,
  releaseBase: string = process.env.BLOOD_RELEASE_URL || DEFAULT_RELEASE_BASE
): Promise<ResolvedDownload> {
  const normalizedInput = versionInput.trim().toLowerCase();
  let pinnedVersion: string | null = null;
  if (!normalizedInput || normalizedInput === "auto") {
    pinnedVersion = findToolchainPin(workingDir)?.version ?? null;
  } else if (normalizedInput !== "latest") {
    pinnedVersion = parseStrictVersion(versionInput);
    if (!pinnedVersion) {
      throw new Error(`Invalid Blood version input '${versionInput}' (expected auto, latest, or X.Y.Z)`);
    }
  }

  if (!pinnedVersion) {
    const manifestUrl = `${releaseBase.replace(/\/+$/, "")}/release/blood/cli/stable.json`;
    try {
      const json = await fetchTextHttps(manifestUrl, githubToken);
      const resolved = parseAnomalyManifest(json, target.anomalyKey, releaseBase);
      return {
        version: resolved.version,
        url: resolved.url,
        sha256: resolved.sha256,
        archiveName: `blood-${resolved.version}-${target.githubTriple}.${target.archiveExt}`,
        sourceRepo: "anomalyco/blood",
      };
    } catch {
      const apiUrl = "https://api.github.com/repos/anomalyco/blood/releases/latest";
      const rel = JSON.parse(await fetchTextHttps(apiUrl, githubToken)) as { tag_name: string };
      const parsed = parseStrictVersion(rel.tag_name);
      if (!parsed) throw new Error(`Invalid latest GitHub tag: ${rel.tag_name}`);
      pinnedVersion = parsed;
    }
  }

  const archiveName = `blood-${pinnedVersion}-${target.githubTriple}.${target.archiveExt}`;
  const tag = `v${pinnedVersion}`;
  const sumsUrl = `https://github.com/anomalyco/blood/releases/download/${tag}/SHA256SUMS.txt`;
  const sums = parseChecksumList(await fetchTextHttps(sumsUrl, githubToken));
  const sha256 = sums.get(archiveName);
  if (!sha256) {
    throw new Error(`SHA256SUMS.txt for ${tag} does not contain ${archiveName}`);
  }
  return {
    version: pinnedVersion,
    url: `https://github.com/anomalyco/blood/releases/download/${tag}/${archiveName}`,
    sha256,
    archiveName,
    sourceRepo: "anomalyco/blood",
  };
}

export function findExtractedToolBinary(extractedDir: string, exeName: string): string {
  const isRegularFile = (p: string): boolean => {
    try {
      return fs.existsSync(p) && fs.statSync(p).isFile();
    } catch {
      return false;
    }
  };

  for (const candidate of [
    path.join(extractedDir, exeName),
    path.join(extractedDir, "bin", exeName),
  ]) {
    if (isRegularFile(candidate)) return candidate;
  }

  const entries = fs.readdirSync(extractedDir, { withFileTypes: true });
  if (entries.length === 1 && entries[0].isDirectory()) {
    const child = path.join(extractedDir, entries[0].name);
    for (const candidate of [path.join(child, exeName), path.join(child, "bin", exeName)]) {
      if (isRegularFile(candidate)) return candidate;
    }
  }

  throw new Error(
    `Expected executable '${exeName}' not found in extracted archive at ${extractedDir}`
  );
}
