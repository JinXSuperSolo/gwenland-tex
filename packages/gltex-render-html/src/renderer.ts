import { symbolChar, type BlockNode, type DocumentNode, type InlineNode, type MathNode } from '@gwenland/gltex';
import { renderMathSvg } from '@gwenland/gltex-render-svg';

export interface RenderOptions {
  mathFormat?: 'html' | 'svg';
}

const MATRIX_DELIMITERS: Record<number, [string, string]> = {
  0: ['', ''],
  1: ['(', ')'],
  2: ['[', ']'],
  3: ['|', '|'],
  4: ['‖', '‖'],
};

// Combining-accent glyphs placed over the base (rendered upward via CSS).
const ACCENT_CHARS: Record<string, string> = {
  hat: '^',
  widehat: '^',
  bar: '‾',
  overline: '‾',
  underline: '_',
  vec: '→',
  tilde: '~',
  widetilde: '~',
  dot: '˙',
  ddot: '¨',
  acute: '´',
  grave: '`',
  check: 'ˇ',
  breve: '˘',
};

// `\left`/`\right` delimiter command names → glyphs. Bare chars pass through.
const DELIMITERS: Record<string, string> = {
  '.': '',
  '\\{': '{',
  '\\}': '}',
  '\\|': '‖',
  '\\langle': '⟨',
  '\\rangle': '⟩',
  '\\lceil': '⌈',
  '\\rceil': '⌉',
  '\\lfloor': '⌊',
  '\\rfloor': '⌋',
  '\\vert': '|',
  '\\Vert': '‖',
};

// Width in em for each spacing kind (matches Rust Spacing codes 0–5).
const SPACING_EM: Record<number, number> = {
  0: 0.167,
  1: 0.222,
  2: 0.278,
  3: -0.167,
  4: 1,
  5: 2,
};

function delimiterHtml(delim: string): string {
  return escapeHtml(DELIMITERS[delim] ?? delim);
}

export function renderHtml(doc: DocumentNode, options: RenderOptions = {}): string {
  const format = options.mathFormat ?? 'html';
  return doc.blocks.map((block) => renderBlock(block, format)).join('\n');
}

function renderBlock(block: BlockNode, format: 'html' | 'svg'): string {
  switch (block.type) {
    case 'heading': {
      const tag = `h${Math.min(block.level, 6)}`;
      return `<${tag} class="gltex-h">${escapeHtml(block.text)}</${tag}>`;
    }
    case 'paragraph':
      return `<p class="gltex-p">${block.inlines.map((inl) => renderInline(inl, format)).join('')}</p>`;
    case 'list': {
      const items = block.items
        .map((item) => `<li>${item.map((inl) => renderInline(inl, format)).join('')}</li>`)
        .join('');
      return `<ul class="gltex-ul">${items}</ul>`;
    }
    case 'math_block':
      if (format === 'svg') {
        return `<div class="gltex-math-block gltex-svg">${renderMathSvg(block.expr)}</div>`;
      }
      return `<div class="gltex-math-block">${renderMathHtml(block.expr)}</div>`;
  }
}

function renderInline(inline: InlineNode, format: 'html' | 'svg'): string {
  switch (inline.type) {
    case 'text':
      return escapeHtml(inline.value);
    case 'math_inline':
      if (format === 'svg') {
        return `<span class="gltex-math-inline gltex-svg">${renderMathSvg(inline.expr)}</span>`;
      }
      return `<span class="gltex-math-inline">${renderMathHtml(inline.expr)}</span>`;
  }
}

function renderMathHtml(math: MathNode): string {
  switch (math.type) {
    case 'text':
      return `<span class="gl-mn">${escapeHtml(math.value)}</span>`;
    case 'symbol':
      return `<span class="gl-mi">${renderSymbolHtml(math.value)}</span>`;
    case 'sup':
      return `<span class="gl-msup">${renderMathHtml(math.base)}<sup>${renderMathHtml(math.sup)}</sup></span>`;
    case 'sub':
      return `<span class="gl-msub">${renderMathHtml(math.base)}<sub>${renderMathHtml(math.sub)}</sub></span>`;
    case 'frac':
      return `<span class="gl-mfrac"><span class="gl-num">${renderMathHtml(math.num)}</span><span class="gl-den">${renderMathHtml(math.den)}</span></span>`;
    case 'sqrt':
      return `<span class="gl-msqrt"><span class="gl-sqrt-sign">&radic;</span><span class="gl-sqrt-inner">${renderMathHtml(math.inner)}</span></span>`;
    case 'op':
      return renderOperatorHtml(math);
    case 'row':
      return `<span class="gl-mrow">${math.nodes.map(renderMathHtml).join('')}</span>`;
    case 'namedop':
      return `<span class="gl-mo gl-fn">${escapeHtml(math.name)}</span>`;
    case 'accent':
      return `<span class="gl-accent" data-accent="${escapeHtml(math.accent)}"><span class="gl-accent-char">${ACCENT_CHARS[math.accent] ?? ''}</span><span class="gl-accent-base">${renderMathHtml(math.base)}</span></span>`;
    case 'styled':
      return `<span class="gl-mi gl-style-${escapeHtml(math.style)}">${renderMathHtml(math.inner)}</span>`;
    case 'delimited':
      return `<span class="gl-delimited"><span class="gl-delim">${delimiterHtml(math.left)}</span>${renderMathHtml(math.inner)}<span class="gl-delim">${delimiterHtml(math.right)}</span></span>`;
    case 'binom':
      return `<span class="gl-binom"><span class="gl-delim">(</span><span class="gl-binom-stack"><span class="gl-binom-top">${renderMathHtml(math.top)}</span><span class="gl-binom-bot">${renderMathHtml(math.bottom)}</span></span><span class="gl-delim">)</span></span>`;
    case 'spacing':
      return `<span class="gl-space" style="display:inline-block;width:${SPACING_EM[math.kind] ?? 0}em"></span>`;
    case 'matrix':
      return renderDelimitedTable('gl-matrix', 'gl-matrix', math.rows, MATRIX_DELIMITERS[math.kind] ?? ['', '']);
    case 'align':
      return renderDelimitedTable('gl-align', 'gl-align', math.rows);
    case 'cases':
      return renderDelimitedTable('gl-cases', 'gl-cases', math.rows, ['{', '']);
  }
}

function renderOperatorHtml(math: Extract<MathNode, { type: 'op' }>): string {
  let html = `<span class="gl-mo">${renderSymbolHtml(math.op)}</span>`;

  if (math.sub || math.sup) {
    html = `<span class="gl-mop">${html}`;
    if (math.sub) {
      html += `<sub>${renderMathHtml(math.sub)}</sub>`;
    }
    if (math.sup) {
      html += `<sup>${renderMathHtml(math.sup)}</sup>`;
    }
    html += '</span>';
  }

  return html;
}

function renderDelimitedTable(
  rootClass: string,
  cellClassPrefix: string,
  rows: MathNode[][],
  delimiters: [string, string] = ['', ''],
): string {
  const [open, close] = delimiters;
  let html = `<span class="${rootClass}">`;
  if (open) {
    html += `<span class="${cellClassPrefix}-delim">${open}</span>`;
  }

  html += `<table class="${cellClassPrefix}-table">`;
  for (const row of rows) {
    html += '<tr>';
    for (const cell of row) {
      html += `<td class="${cellClassPrefix}-cell">${renderMathHtml(cell)}</td>`;
    }
    html += '</tr>';
  }
  html += '</table>';

  if (close) {
    html += `<span class="${cellClassPrefix}-delim">${close}</span>`;
  }
  html += '</span>';
  return html;
}

function renderSymbolHtml(symbol: string): string {
  return escapeHtml(symbolChar(symbol));
}

function escapeHtml(str: string): string {
  return str
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}
