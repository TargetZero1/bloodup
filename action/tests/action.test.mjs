import test from "node:test";
import assert from "node:assert/strict";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const lib = require("../.test-lib.cjs");

test("detectRunnerTarget supports all 4 published Blood targets and rejects others", () => {
  assert.equal(lib.detectRunnerTarget("linux", "x64").anomalyKey, "linux-x64");
  assert.equal(lib.detectRunnerTarget("linux", "arm64").anomalyKey, "linux-arm64");
  assert.equal(lib.detectRunnerTarget("darwin", "arm64").anomalyKey, "macos-arm64");
  assert.equal(lib.detectRunnerTarget("win32", "x64").anomalyKey, "windows-x64");
  assert.throws(() => lib.detectRunnerTarget("darwin", "x64"));
  assert.throws(() => lib.detectRunnerTarget("win32", "arm64"));
});

test("parseBloodToolchainPin reads root pin and ignores comments and nested fields", () => {
  const manifest = `
    Workspace {
      // toolchain: "0.0.1"
      members: ["pkg/*"]
      toolchain: "0.0.28"
      nested: Meta {
        toolchain: "0.0.99"
      }
    }
  `;
  assert.equal(lib.parseBloodToolchainPin(manifest), "0.0.28");
  assert.equal(lib.parseBloodToolchainPin("Package { name: \"x\" }"), null);
});

test("parseChecksumList and parseAnomalyManifest fail closed", () => {
  const goodHash = "a".repeat(64);
  const map = lib.parseChecksumList(`${goodHash}  blood-0.0.28-linux-x86_64.tar.gz\n`);
  assert.equal(map.get("blood-0.0.28-linux-x86_64.tar.gz"), goodHash);
  assert.throws(() => lib.parseChecksumList(`${goodHash} bad.tar.gz\n`));
  assert.throws(() => lib.parseChecksumList(`${goodHash}  dup.gz\n${"b".repeat(64)}  dup.gz\n`));

  const manifest = JSON.stringify({
    schema: 1,
    app: "blood",
    release: {
      version: "0.0.28",
      targets: { "linux-x64": { url: "/release/blood/files/x.tar.gz", sha256: "ABC" } },
      revoked_versions: ["0.0.20"],
    },
  });
  const ok = lib.parseAnomalyManifest(manifest, "linux-x64", "https://anoma.ly");
  assert.equal(ok.url, "https://anoma.ly/release/blood/files/x.tar.gz");
  assert.equal(ok.sha256, "abc");

  const revoked = manifest.replace("0.0.20", "0.0.28");
  assert.throws(() => lib.parseAnomalyManifest(revoked, "linux-x64", "https://anoma.ly"));
});

test("restoreWindowsProofMtimes restores UTC timestamps and deletes sidecar", () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "bloodup-act-mtimes-"));
  try {
    const p1 = path.join(tmp, "share", "blood", "std-store", "k2-std", "0a1b", "proofs", "a.k2p");
    const p2 = path.join(tmp, "share", "blood", "std-store", "k2-std", "0a1b", "proofs", "b.k2p");
    fs.mkdirSync(path.dirname(p1), { recursive: true });
    fs.writeFileSync(p1, "a");
    fs.writeFileSync(p2, "b");

    const unixMsA = 1_798_588_801_234;
    const unixMsB = 1_798_588_805_678;
    const ticksA = lib.DOTNET_TO_UNIX_TICKS + BigInt(unixMsA) * 10_000n;
    const ticksB = lib.DOTNET_TO_UNIX_TICKS + BigInt(unixMsB) * 10_000n;
    const buf = Buffer.alloc(16);
    buf.writeBigInt64LE(ticksA, 0);
    buf.writeBigInt64LE(ticksB, 8);
    const sidecar = path.join(tmp, lib.PROOF_MTIMES_ENTRY);
    fs.writeFileSync(sidecar, buf);

    const restored = lib.restoreWindowsProofMtimes(tmp);
    assert.equal(restored, 2);
    assert.equal(fs.existsSync(sidecar), false);
    assert.equal(Math.round(fs.statSync(p1).mtimeMs), unixMsA);
    assert.equal(Math.round(fs.statSync(p2).mtimeMs), unixMsB);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});

test("validateToolchainDir checks sysroot.k2 and sha256 provenance", () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "bloodup-act-val-"));
  try {
    fs.mkdirSync(path.join(tmp, "bin"), { recursive: true });
    fs.mkdirSync(path.join(tmp, "share", "blood", "std-store"), { recursive: true });
    fs.writeFileSync(path.join(tmp, "bin", "blood.exe"), "stub");
    fs.writeFileSync(path.join(tmp, "share", "blood", "std-store", "sysroot.k2"), "k2");
    fs.writeFileSync(path.join(tmp, ".archive-sha256"), "deadbeef");

    assert.equal(lib.validateToolchainDir(tmp, "0.0.28", true, "deadbeef", false).ok, true);
    assert.equal(lib.validateToolchainDir(tmp, "0.0.28", true, "wrongsha", false).ok, false);
    fs.writeFileSync(path.join(tmp, "share", "blood", "std-store", "sysroot.k2"), "");
    assert.equal(lib.validateToolchainDir(tmp, "0.0.28", true, "deadbeef", false).ok, false);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});

test("resolveCachePaths uses v1/pkgs instead of stale pkgs/", () => {
  const posix = lib.resolveCachePaths("linux", {}, "/home/dev");
  assert.equal(posix.pkgsDir.replace(/\\/g, "/"), "/home/dev/.cache/blood/v1/pkgs");
  const win = lib.resolveCachePaths("win32", { LOCALAPPDATA: "C:\\Users\\dev\\AppData\\Local" }, "C:\\Users\\dev");
  assert.ok(win.pkgsDir.endsWith(path.join("blood", "cache", "v1", "pkgs")));
  assert.deepEqual(lib.shouldEnableCache("auto", "release"), { restore: true, save: false });
  assert.deepEqual(lib.shouldEnableCache("auto", "push"), { restore: true, save: true });
});

test("problem matcher regex matches Blood compiler error lines", () => {
  const matcher = JSON.parse(
    fs.readFileSync(path.resolve(import.meta.dirname, "../../.github/blood-problem-matcher.json"), "utf8")
  );
  const re = new RegExp(matcher.problemMatcher[0].pattern[0].regexp);
  const m = re.exec("src/main.blood:14:9: error[type_mismatch]: expected u64, got str");
  assert.ok(m);
  assert.equal(m[1], "src/main.blood");
  assert.equal(m[2], "14");
  assert.equal(m[3], "9");
  assert.equal(m[4], "error");
});

test("findExtractedToolBinary finds flat, bin/, and nested binaries and throws when missing", () => {
  const flat = fs.mkdtempSync(path.join(os.tmpdir(), "bloodup-act-tool-flat-"));
  const withBin = fs.mkdtempSync(path.join(os.tmpdir(), "bloodup-act-tool-bin-"));
  const nested = fs.mkdtempSync(path.join(os.tmpdir(), "bloodup-act-tool-nested-"));
  const missing = fs.mkdtempSync(path.join(os.tmpdir(), "bloodup-act-tool-miss-"));
  try {
    const flatBin = path.join(flat, "bwc.exe");
    fs.writeFileSync(flatBin, "flat");
    assert.equal(lib.findExtractedToolBinary(flat, "bwc.exe"), flatBin);

    const binSub = path.join(withBin, "bin", "bwc");
    fs.mkdirSync(path.dirname(binSub), { recursive: true });
    fs.writeFileSync(binSub, "bin");
    assert.equal(lib.findExtractedToolBinary(withBin, "bwc"), binSub);

    const wrapped = path.join(nested, "bwc-0.1.0-linux-x64", "bin", "bwc");
    fs.mkdirSync(path.dirname(wrapped), { recursive: true });
    fs.writeFileSync(wrapped, "wrapped");
    assert.equal(lib.findExtractedToolBinary(nested, "bwc"), wrapped);

    assert.throws(() => lib.findExtractedToolBinary(missing, "bwc.exe"));
  } finally {
    for (const dir of [flat, withBin, nested, missing]) {
      fs.rmSync(dir, { recursive: true, force: true });
    }
  }
});
