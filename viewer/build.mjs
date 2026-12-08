// Bundles the viewer into dist/harmo-viewer.js and dist/harmo-viewer.css, which the Rust
// `view` command embeds in the pages it writes.
import { build } from "esbuild";

await build({
  entryPoints: { "harmo-viewer": "src/page.ts" },
  outdir: "dist",
  bundle: true,
  minify: true,
  format: "iife",
  globalName: "HarmoViewer",
  target: "es2022",
  legalComments: "none",
  logLevel: "info",
});
