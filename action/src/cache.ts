import * as crypto from "node:crypto";
import * as fs from "node:fs";
import * as path from "node:path";

export type CachePaths = {
  cacheRoot: string;
  pkgsDir: string;
  objsDir: string;
  bloodDbDir: string;
};

/**
 * Resolves Blood's real v0.0.23+ cache directories, using `v1/pkgs` (fixing #12527)
 * rather than the stale `pkgs/` directory.
 */
export function resolveCachePaths(
  platform: string,
  env: NodeJS.ProcessEnv,
  homeDir: string
): CachePaths {
  let cacheRoot: string;
  if (env.BLOOD_CACHE_DIR && env.BLOOD_CACHE_DIR.trim().length > 0) {
    cacheRoot = env.BLOOD_CACHE_DIR.trim();
  } else if (platform === "win32") {
    const localAppData = env.LOCALAPPDATA || path.join(homeDir, "AppData", "Local");
    cacheRoot = path.join(localAppData, "blood", "cache");
  } else if (env.XDG_CACHE_HOME && env.XDG_CACHE_HOME.trim().length > 0) {
    cacheRoot = path.join(env.XDG_CACHE_HOME.trim(), "blood");
  } else {
    cacheRoot = path.join(homeDir, ".cache", "blood");
  }

  return {
    cacheRoot,
    pkgsDir: path.join(cacheRoot, "v1", "pkgs"),
    objsDir: path.join(cacheRoot, "objs"),
    bloodDbDir: env.BLOOD_DB?.trim() || path.join(cacheRoot, "ci-db"),
  };
}

export function shouldEnableCache(
  mode: string,
  eventName: string
): { restore: boolean; save: boolean } {
  const norm = mode.trim().toLowerCase();
  if (norm === "false" || norm === "0" || norm === "no") {
    return { restore: false, save: false };
  }
  if (norm === "true" || norm === "1" || norm === "yes") {
    return { restore: true, save: true };
  }
  // 'auto': restore everywhere, skip saving on release/tag events.
  const isRelease = eventName === "release";
  return { restore: true, save: !isRelease };
}

export function computeCacheKey(
  platform: string,
  arch: string,
  bloodVersion: string,
  workingDir: string,
  includeObjects: boolean,
  includeBloodDb: boolean
): { primaryKey: string; restoreKeys: string[] } {
  const hash = crypto.createHash("sha256");
  const candidates = ["package.lock", "workspace.blood", "package.blood"];
  let hashedAny = false;
  for (const rel of candidates) {
    const full = path.join(workingDir, rel);
    if (fs.existsSync(full) && fs.statSync(full).isFile()) {
      hash.update(rel);
      hash.update("\0");
      hash.update(fs.readFileSync(full));
      hash.update("\0");
      hashedAny = true;
    }
  }
  const digest = hashedAny ? hash.digest("hex").slice(0, 16) : "nolock";
  const scope = [
    includeObjects ? "objs" : "noobj",
    includeBloodDb ? "db" : "nodb",
  ].join("-");
  const prefix = `bloodup-v1-${platform}-${arch}-${bloodVersion}-${scope}-`;
  return {
    primaryKey: `${prefix}${digest}`,
    restoreKeys: [prefix, `bloodup-v1-${platform}-${arch}-${bloodVersion}-`],
  };
}
