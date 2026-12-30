import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";

export type ValidationResult = {
  ok: boolean;
  reason?: string;
};

export function sysrootSentinelPath(toolchainDir: string, isWindows: boolean): string {
  return isWindows
    ? path.join(toolchainDir, "share", "blood", "std-store", "sysroot.k2")
    : path.join(toolchainDir, "std-store", "sysroot.k2");
}

export function bloodBinaryPath(toolchainDir: string, isWindows: boolean): string {
  return isWindows
    ? path.join(toolchainDir, "bin", "blood.exe")
    : path.join(toolchainDir, "blood");
}

/**
 * Validates a freshly extracted or cache-restored Blood toolchain (#641 & #11881):
 * checks binary presence, non-empty regular sysroot.k2 sentinel, recorded archive
 * SHA-256 (when provided), and runs an isolated `blood --version` smoke check.
 */
export function validateToolchainDir(
  toolchainDir: string,
  expectedVersion: string,
  isWindows: boolean,
  expectedSha256?: string,
  runSmoke: boolean = true
): ValidationResult {
  const bloodBin = bloodBinaryPath(toolchainDir, isWindows);
  if (!fs.existsSync(bloodBin) || !fs.statSync(bloodBin).isFile()) {
    return { ok: false, reason: `missing blood binary at ${bloodBin}` };
  }

  const sentinel = sysrootSentinelPath(toolchainDir, isWindows);
  if (!fs.existsSync(sentinel)) {
    return { ok: false, reason: `missing std-store/sysroot.k2 at ${sentinel}` };
  }
  const sStat = fs.lstatSync(sentinel);
  if (!sStat.isFile() || sStat.size === 0) {
    return { ok: false, reason: `std-store/sysroot.k2 is empty or not a regular file` };
  }

  if (expectedSha256) {
    const shaFile = path.join(toolchainDir, ".archive-sha256");
    if (!fs.existsSync(shaFile)) {
      return { ok: false, reason: "missing .archive-sha256 provenance marker" };
    }
    const recorded = fs.readFileSync(shaFile, "utf8").trim().toLowerCase();
    if (recorded !== expectedSha256.toLowerCase()) {
      return { ok: false, reason: `cached archive sha256 mismatch (${recorded} != ${expectedSha256})` };
    }
  }

  if (runSmoke) {
    const tmpCwd = fs.mkdtempSync(path.join(os.tmpdir(), "bloodup-smoke-"));
    try {
      const stdout = execFileSync(bloodBin, ["--version"], {
        cwd: tmpCwd,
        encoding: "utf8",
        stdio: ["ignore", "pipe", "pipe"],
        timeout: 15_000,
        env: {
          ...process.env,
          BLOOD_TOOLCHAIN: "local",
          BLOOD_TOOLCHAIN_AUTO: "0",
          BLOOD_CALLS: "off",
        },
      });
      const firstLine = stdout.split(/\r?\n/)[0]?.trim() ?? "";
      const prefix = `blood ${expectedVersion}`;
      if (!firstLine.startsWith(prefix)) {
        return {
          ok: false,
          reason: `unexpected version output '${firstLine}' (expected prefix '${prefix}')`,
        };
      }
    } catch (err) {
      return { ok: false, reason: `blood --version smoke check failed: ${String(err)}` };
    } finally {
      fs.rmSync(tmpCwd, { recursive: true, force: true });
    }
  }

  return { ok: true };
}
