import * as fs from "node:fs";
import * as path from "node:path";

export const PROOF_MTIMES_ENTRY = ".blood-proof-mtimes";
export const DOTNET_TO_UNIX_TICKS = 621_355_968_000_000_000n;

export function isProofEntry(normalizedPath: string): boolean {
  if (normalizedPath.endsWith("/")) return false;
  return /^share\/blood\/std-store\/k2-std\/[0-9a-fA-F]+\/proofs\/.+$/.test(normalizedPath);
}

export function dotnetTicksToUnixMs(ticks: bigint): number {
  if (ticks < 0n) {
    throw new Error(`Negative .NET ticks value: ${ticks.toString()}`);
  }
  const unixTicks = ticks - DOTNET_TO_UNIX_TICKS;
  return Number(unixTicks / 10_000n);
}

function collectRelativeFiles(rootDir: string, currentDir: string, out: string[]): void {
  for (const entry of fs.readdirSync(currentDir, { withFileTypes: true })) {
    const full = path.join(currentDir, entry.name);
    if (entry.isDirectory()) {
      collectRelativeFiles(rootDir, full, out);
    } else if (entry.isFile()) {
      const rel = path.relative(rootDir, full).replace(/\\/g, "/");
      if (isProofEntry(rel)) {
        out.push(rel);
      }
    }
  }
}

/**
 * Restores exact UTC timestamps on Windows extracted proof files from
 * `.blood-proof-mtimes` (raw little-endian 8-byte .NET DateTime.Ticks in strict
 * ASCII/ordinal order) and removes the sidecar file afterward.
 */
export function restoreWindowsProofMtimes(extractedRoot: string): number {
  const sidecarPath = path.join(extractedRoot, PROOF_MTIMES_ENTRY);
  if (!fs.existsSync(sidecarPath)) {
    return 0;
  }

  const raw = fs.readFileSync(sidecarPath);
  if (raw.length % 8 !== 0) {
    throw new Error(`.blood-proof-mtimes length (${raw.length}) is not a multiple of 8`);
  }

  const proofFiles: string[] = [];
  collectRelativeFiles(extractedRoot, extractedRoot, proofFiles);
  // Strict ASCII/ordinal sort matching package-windows.ps1 StringComparer.Ordinal.
  proofFiles.sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));

  const count = raw.length / 8;
  if (count !== proofFiles.length) {
    throw new Error(
      `.blood-proof-mtimes entry count mismatch: expected ${proofFiles.length}, found ${count}`
    );
  }

  for (let i = 0; i < count; i++) {
    const ticks = raw.readBigInt64LE(i * 8);
    const unixMs = dotnetTicksToUnixMs(ticks);
    const target = path.join(extractedRoot, ...proofFiles[i].split("/"));
    const when = new Date(unixMs);
    fs.utimesSync(target, when, when);
  }

  fs.unlinkSync(sidecarPath);
  return count;
}
