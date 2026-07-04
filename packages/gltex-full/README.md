# @gwenland/gltex-full

Batteries-included [GLTeX](../../README.md) for websites. One import gives you the
WASM loader, IR decoder, and both renderers behind a single one-call API.

For granular control or smaller bundles, use the individual packages
(`@gwenland/gltex`, `@gwenland/gltex-render-html`, `@gwenland/gltex-render-svg`)
directly — `gltex-full` simply re-exports all of them on top of the convenience API.

## Install

```sh
pnpm add @gwenland/gltex-full
```

You also need to serve the WASM binary. Copy the preset you want from the package
(or the build output) to a public path — `gltex-ams-lite.wasm` is the default.

## Usage

```ts
import { GLTeX } from '@gwenland/gltex-full';

// Loads /gltex-ams-lite.wasm by default (the full website feature set).
const gltex = await GLTeX.load();

// Render straight into a DOM element:
gltex.render(source, document.querySelector('#preview')!);

// …or get the HTML string:
const html = gltex.renderToString(source);

// SVG math instead of HTML math:
gltex.render(source, el, { mathFormat: 'svg' });
```

### Load options

```ts
await GLTeX.load({ preset: 'core' });             // smaller WASM, fewer features
await GLTeX.load({ baseUrl: '/assets/wasm' });    // where the .wasm is served
await GLTeX.load({ wasmUrl: 'https://cdn/….wasm' }); // explicit URL / CDN
```

| Preset      | Features                                   |
| ----------- | ------------------------------------------ |
| `core`      | headings, lists, inline/block math, frac, sqrt, sub/sup, basic symbols |
| `matrix`    | core + matrix environments                 |
| `ams-lite`  | core + matrix + align + cases + expanded symbols (**default**) |

### Error handling

`render()` shows a styled `.gltex-error` box on parse failure by default. Pass
`{ showErrors: false }` to rethrow instead and handle `GLTeXError` yourself.

### Escape hatch

```ts
const doc = gltex.parse(source);   // the decoded DocumentNode AST
```

`WasmEngine`, `Decoder`, `renderHtml`, `renderMathSvg`, and all GLTeX types are
re-exported from this package as well.
