/**
 * @gwenland/gltex-full — batteries-included GLTeX for websites.
 *
 * Bundles the WASM loader, IR decoder, and both renderers behind a single
 * one-call API so a site only needs one import:
 *
 * ```ts
 * import { GLTeX } from '@gwenland/gltex-full';
 *
 * const gltex = await GLTeX.load();              // fetches the ams-lite WASM
 * gltex.render(input, document.querySelector('#out')!);   // parse + render
 * const html = gltex.renderToString(input);      // or just get the string
 * ```
 *
 * Everything from the underlying packages is re-exported, so power users can
 * still reach for `WasmEngine`, `Decoder`, `renderHtml`, `renderMathSvg`, etc.
 */
import {
  GLTeXError,
  WasmEngine,
  type DocumentNode,
} from '@gwenland/gltex';
import { renderHtml, type RenderOptions } from '@gwenland/gltex-render-html';

// Re-export the full underlying surface for power users / tree-shaking.
export * from '@gwenland/gltex';
export * from '@gwenland/gltex-render-html';
export * from '@gwenland/gltex-render-svg';

/** Built-in WASM preset names that ship with GLTeX. */
export type GLTeXPreset = 'core' | 'matrix' | 'ams-lite';

const PRESET_FILES: Record<GLTeXPreset, string> = {
  core: 'gltex-core.wasm',
  matrix: 'gltex-matrix.wasm',
  'ams-lite': 'gltex-ams-lite.wasm',
};

export interface GLTeXLoadOptions {
  /**
   * Which built-in WASM preset to load. Defaults to `'ams-lite'` (the full
   * website feature set: matrix, align, cases, and the expanded symbol table).
   */
  preset?: GLTeXPreset;
  /**
   * Base path the preset file is served from. Defaults to `'/'`.
   * Ignored when {@link GLTeXLoadOptions.wasmUrl} is provided.
   */
  baseUrl?: string;
  /**
   * Explicit URL (or `Request`) for the `.wasm` binary. Overrides
   * {@link GLTeXLoadOptions.preset} and {@link GLTeXLoadOptions.baseUrl}.
   */
  wasmUrl?: string | URL | Request;
}

export interface GLTeXRenderOptions extends RenderOptions {
  /**
   * When a parse error occurs in {@link GLTeX.render}, render a styled error
   * box instead of throwing. Defaults to `true`. Set `false` to rethrow.
   */
  showErrors?: boolean;
}

function resolveWasmUrl(options: GLTeXLoadOptions): string | URL | Request {
  if (options.wasmUrl !== undefined) {
    return options.wasmUrl;
  }
  const preset = options.preset ?? 'ams-lite';
  const base = options.baseUrl ?? '/';
  const sep = base.endsWith('/') ? '' : '/';
  return `${base}${sep}${PRESET_FILES[preset]}`;
}

/**
 * High-level GLTeX façade. Create one with {@link GLTeX.load}, then reuse it
 * for every render — the WASM engine is loaded once and kept warm.
 */
export class GLTeX {
  private constructor(private readonly engine: WasmEngine) {}

  /** Load the WASM engine and return a ready-to-use GLTeX instance. */
  public static async load(options: GLTeXLoadOptions = {}): Promise<GLTeX> {
    const engine = await WasmEngine.load(resolveWasmUrl(options));
    return new GLTeX(engine);
  }

  /**
   * Wrap an already-instantiated {@link WasmEngine}. Useful when you have the
   * WASM bytes in hand (e.g. bundled or pre-fetched) and used
   * {@link WasmEngine.instantiate} yourself.
   */
  public static fromEngine(engine: WasmEngine): GLTeX {
    return new GLTeX(engine);
  }

  /** Parse input into the document AST (escape hatch for custom rendering). */
  public parse(input: string): DocumentNode {
    return this.engine.parseDocument(input);
  }

  /** Parse and render input to an HTML string. */
  public renderToString(input: string, options: RenderOptions = {}): string {
    return renderHtml(this.parse(input), options);
  }

  /**
   * Parse and render input directly into a DOM element. Parse errors are shown
   * as a styled error box unless `showErrors` is `false`.
   */
  public render(
    input: string,
    target: Element,
    options: GLTeXRenderOptions = {},
  ): void {
    const { showErrors = true, ...renderOptions } = options;
    try {
      target.innerHTML = this.renderToString(input, renderOptions);
    } catch (error) {
      if (!showErrors) {
        throw error;
      }
      target.innerHTML = errorBox(error);
    }
  }
}

function errorBox(error: unknown): string {
  const message =
    error instanceof GLTeXError || error instanceof Error
      ? error.message
      : String(error);
  return `<div class="gltex-error" role="alert">${escapeHtml(message)}</div>`;
}

function escapeHtml(str: string): string {
  return str
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}
