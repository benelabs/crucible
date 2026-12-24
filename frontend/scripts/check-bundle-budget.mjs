// Fails the build when the JS and CSS that index.html loads on first paint
// (entry script, modulepreload links and stylesheets) exceed the budget in
// bundle-budget.json. Sizes are gzip levels 9, matching what a CDN serves.
import { readFileSync } from 'node:fs';
import { gzipSync } from 'node:zlib';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const distDir = join(root, 'dist');
const budget = JSON.parse(readFileSync(join(root, 'bundle-budget.json'), 'utf8'));

const html = readFileSync(join(distDir, 'index.html'), 'utf8');
const refs = [...html.matchAll(/(?:src|href)="\/?([^"]+\.(?:js|css))"/g)].map((m) => m[1]);
if (refs.length === 0) {
  console.error('No entry scripts or stylesheets found in dist/index.html. Run the build first.');
  process.exit(1);
}

const totals = { js: 0, css: 0 };
const rows = [];
for (const ref of [...new Set(refs)]) {
  const bytes = readFileSync(join(distDir, ref));
  const gz = gzipSync(bytes, { level: 9 }).length;
  const kind = ref.endsWith('.css') ? 'css' : 'js';
  totals[kind] += gz;
  rows.push({ kind, ref, gz });
}

const KiB = 1024;
const limits = {
  js: budget.initialJsGzipKiB * KiB,
  css: budget.initialCssGzipKiB * KiB,
};

for (const row of rows) {
  console.log(`${row.kind.padEnd(4)} ${(row.gz / KiB).toFixed(2).padStart(8)} KiB gz  ${row.ref}`);
}

let failed = false;
for (const kind of ['js', 'css']) {
  const used = totals[kind];
  const limit = limits[kind];
  const status = used > limit ? 'OVER BUDGET' : 'ok';
  console.log(`initial ${kind.toUpperCase()}: ${(used / KiB).toFixed(2)} KiB gz / budget ${(limit / KiB).toFixed(2)} KiB gz  [${status}]`);
  if (used > limit) failed = true;
}

if (failed) {
  console.error('\nBundle budget exceeded. Reduce the initial load, or raise bundle-budget.json with a justification in the PR.');
  process.exit(1);
}
