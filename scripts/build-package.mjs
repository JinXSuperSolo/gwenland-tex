// Shared package build: minified ESM bundle + type declarations.
//
// Usage (run from a package directory):
//   node ../../scripts/build-package.mjs
//
// - esbuild bundles src/index.ts into a single minified dist/index.js.
// - Workspace siblings (@gwenland/*) stay EXTERNAL so each package remains
//   independently importable and the shared symbol table is never duplicated.
// - tsc emits .d.ts declarations only (esbuild handles the JS).

import { build } from 'esbuild';
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';

const pkg = JSON.parse(readFileSync('package.json', 'utf8'));

// Treat every declared dependency (and any @gwenland/* sibling) as external.
const external = [
  ...Object.keys(pkg.dependencies ?? {}),
  ...Object.keys(pkg.peerDependencies ?? {}),
  '@gwenland/*',
];

const result = await build({
  entryPoints: ['src/index.ts'],
  outfile: 'dist/index.js',
  bundle: true,
  minify: true,
  format: 'esm',
  platform: 'browser',
  target: 'es2020',
  external,
  legalComments: 'none',
  metafile: true,
});

// Emit declarations (.d.ts) without re-emitting JS.
// Resolve the local TypeScript CLI relative to the package CWD (handles pnpm
// hoisting) so we don't depend on a shell-resolved `tsc`.
const require = createRequire(`${process.cwd()}/`);
const tscBin = require.resolve('typescript/bin/tsc');
execFileSync(process.execPath, [tscBin, '--emitDeclarationOnly'], { stdio: 'inherit' });

const out = result.metafile.outputs['dist/index.js'];
const bytes = out ? out.bytes : 0;
console.log(`  ${pkg.name}: dist/index.js = ${bytes} bytes minified`);
