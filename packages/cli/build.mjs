// Bundles the CLI and @aiku/core into one file, dist/aiku.mjs, that runs on plain Node.
import { build } from "esbuild";

await build({
  entryPoints: ["src/main.ts"],
  outfile: "dist/aiku.mjs",
  bundle: true,
  platform: "node",
  format: "esm",
  target: "node24",
  banner: { js: "#!/usr/bin/env node" },
  logLevel: "warning",
});
