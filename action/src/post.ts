import * as cache from "@actions/cache";
import * as core from "@actions/core";
import * as fs from "node:fs";

async function run(): Promise<void> {
  const shouldSave = core.getState("bloodup_cache_save") === "true";
  const cacheHit = core.getState("bloodup_cache_hit") === "true";
  const primaryKey = core.getState("bloodup_cache_key");
  const rawPaths = core.getState("bloodup_cache_paths");

  if (!shouldSave || cacheHit || !primaryKey || !rawPaths) {
    return;
  }

  const parsedPaths = JSON.parse(rawPaths) as string[];
  const existing = parsedPaths.filter((p) => fs.existsSync(p));
  if (existing.length === 0) {
    core.info("No Blood cache directories were created during this run; skipping cache save.");
    return;
  }

  try {
    await cache.saveCache(existing, primaryKey);
    core.info(`Saved Blood cache under key: ${primaryKey}`);
  } catch (err) {
    core.warning(`Failed to save Blood cache: ${err instanceof Error ? err.message : String(err)}`);
  }
}

run().catch((err) => {
  core.warning(`Post-action cache error: ${err instanceof Error ? err.message : String(err)}`);
});
