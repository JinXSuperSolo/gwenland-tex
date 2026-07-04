import { symbolChar, type MathNode } from '@gwenland/gltex';

export interface SvgLayout {
  html: string;
  width: number;
  height: number;
  depth: number;
}

interface TableLayoutOptions {
  colSpacing: number;
  rowSpacing: number;
  paddingX: number;
  paddingY: number;
  alignMode: 'center' | 'alternating' | 'left';
}

export function renderMathSvg(node: MathNode): string {
  const layout = computeLayout(node, 1);
  const width = Math.max(layout.width, 1);
  const height = Math.max(layout.height, 1);
  const viewBox = `0 0 ${width} ${height}`;

  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${viewBox}" width="${width}px" height="${height}px" class="gltex-math-svg" style="vertical-align: -${layout.depth}px; display: inline-block; overflow: visible;">${layout.html}</svg>`;
}

export function computeLayout(node: MathNode, sizeScale = 1): SvgLayout {
  switch (node.type) {
    case 'text':
      return textLayout(node.value, sizeScale, 'var(--font-mono, monospace)', 8, 3);
    case 'symbol':
      return textLayout(symbolChar(node.value), sizeScale, 'var(--font-sans, sans-serif)', 10, 2);
    case 'row':
      return rowLayout(node.nodes, sizeScale);
    case 'frac':
      return fractionLayout(node.num, node.den, sizeScale);
    case 'sqrt':
      return sqrtLayout(node.inner, sizeScale);
    case 'sup':
      return scriptLayout(node.base, node.sup, sizeScale, 'sup');
    case 'sub':
      return scriptLayout(node.base, node.sub, sizeScale, 'sub');
    case 'op':
      return operatorLayout(node, sizeScale);
    case 'namedop':
      return textLayout(node.name, sizeScale, 'var(--font-sans, sans-serif)', 8, 2);
    case 'accent':
      return accentLayout(node.accent, node.base, sizeScale);
    case 'styled':
      return computeLayout(node.inner, sizeScale);
    case 'delimited':
      return delimitedLayout(node.left, node.right, node.inner, sizeScale);
    case 'binom':
      return binomLayout(node.top, node.bottom, sizeScale);
    case 'spacing':
      return spacingLayout(node.kind, sizeScale);
    case 'matrix':
      return matrixLayout(node.kind, node.rows, sizeScale);
    case 'align':
      return alignLayout(node.rows, sizeScale);
    case 'cases':
      return casesLayout(node.rows, sizeScale);
  }
}

function textLayout(
  value: string,
  sizeScale: number,
  fontFamily: string,
  widthFactor: number,
  depthFactor: number,
): SvgLayout {
  const fontSize = 14 * sizeScale;
  const height = 16 * sizeScale;
  const baseline = 12 * sizeScale;
  const width = Math.max(value.length * widthFactor * sizeScale, 1);
  const html = `<text x="0" y="${baseline}" font-family="${fontFamily}" font-size="${fontSize}px" fill="currentColor">${escapeXml(value)}</text>`;

  return { html, width, height, depth: depthFactor * sizeScale };
}

function rowLayout(nodes: MathNode[], sizeScale: number): SvgLayout {
  if (nodes.length === 0) {
    return emptyLayout();
  }

  let totalWidth = 0;
  let maxHeight = 0;
  let maxDepth = 0;
  const children: string[] = [];

  for (const child of nodes) {
    const layout = computeLayout(child, sizeScale);
    children.push(`<g transform="translate(${totalWidth}, 0)">${layout.html}</g>`);
    totalWidth += layout.width + inlineSpacing(child, sizeScale);
    maxHeight = Math.max(maxHeight, layout.height);
    maxDepth = Math.max(maxDepth, layout.depth);
  }

  return {
    html: children.join(''),
    width: totalWidth,
    height: maxHeight,
    depth: maxDepth,
  };
}

function fractionLayout(numNode: MathNode, denNode: MathNode, sizeScale: number): SvgLayout {
  const num = computeLayout(numNode, sizeScale * 0.85);
  const den = computeLayout(denNode, sizeScale * 0.85);
  const width = Math.max(num.width, den.width) + 8 * sizeScale;
  const baseline = 12 * sizeScale;
  const lineY = baseline - 4 * sizeScale;
  const numX = (width - num.width) / 2;
  const denX = (width - den.width) / 2;
  const numY = lineY - num.height + num.depth - 2 * sizeScale;
  const denY = lineY + 6 * sizeScale;
  const height = num.height + den.height + 6 * sizeScale;
  const depth = den.height + 2 * sizeScale;
  const html = [
    `<g transform="translate(${numX}, ${numY})">${num.html}</g>`,
    `<line x1="0" y1="${lineY}" x2="${width}" y2="${lineY}" stroke="currentColor" stroke-width="${1 * sizeScale}"/>`,
    `<g transform="translate(${denX}, ${denY})">${den.html}</g>`,
  ].join('');

  return { html, width, height, depth };
}

function sqrtLayout(innerNode: MathNode, sizeScale: number): SvgLayout {
  const inner = computeLayout(innerNode, sizeScale);
  const width = inner.width + 12 * sizeScale;
  const baseline = 12 * sizeScale;
  const topY = baseline - inner.height + inner.depth - 2 * sizeScale;
  const bottomY = baseline + inner.depth;
  const midY = (topY + bottomY) / 2;
  const path = `M 2,${midY} L 5,${midY} L 8,${bottomY} L 10,${topY} L ${width},${topY}`;
  const html = [
    `<path d="${path}" fill="none" stroke="currentColor" stroke-width="${1.2 * sizeScale}" stroke-linecap="round" stroke-linejoin="round"/>`,
    `<g transform="translate(${10 * sizeScale}, 0)">${inner.html}</g>`,
  ].join('');

  return {
    html,
    width,
    height: inner.height + 6 * sizeScale,
    depth: inner.depth,
  };
}

function scriptLayout(baseNode: MathNode, scriptNode: MathNode, sizeScale: number, kind: 'sup' | 'sub'): SvgLayout {
  const base = computeLayout(baseNode, sizeScale);
  const script = computeLayout(scriptNode, sizeScale * 0.7);
  const x = base.width + sizeScale;
  const y = kind === 'sup' ? -6 * sizeScale : 6 * sizeScale;
  const html = [
    `<g>${base.html}</g>`,
    `<g transform="translate(${x}, ${y})">${script.html}</g>`,
  ].join('');

  return {
    html,
    width: base.width + script.width + sizeScale,
    height: kind === 'sup' ? Math.max(base.height, base.height - y + script.height) : base.height + y,
    depth: kind === 'sup' ? base.depth : Math.max(base.depth, y + script.depth),
  };
}

function operatorLayout(node: Extract<MathNode, { type: 'op' }>, sizeScale: number): SvgLayout {
  const opChar = symbolChar(node.op);
  const baseline = 12 * sizeScale;
  const opWidth = 16 * sizeScale;
  const opHeight = 22 * sizeScale;
  const opDepth = 4 * sizeScale;
  const opGlyph = `<text x="0" y="${baseline + 2 * sizeScale}" font-family="var(--font-sans, sans-serif)" font-size="${20 * sizeScale}px" fill="currentColor">${escapeXml(opChar)}</text>`;

  if (!node.sub && !node.sup) {
    return { html: opGlyph, width: opWidth, height: opHeight, depth: opDepth };
  }

  const sub = node.sub ? computeLayout(node.sub, sizeScale * 0.65) : undefined;
  const sup = node.sup ? computeLayout(node.sup, sizeScale * 0.65) : undefined;
  const width = Math.max(opWidth, sub?.width ?? 0, sup?.width ?? 0);
  const opX = (width - opWidth) / 2;
  const parts = [`<g transform="translate(${opX}, 0)">${opGlyph}</g>`];
  let topExtra = 0;
  let bottomExtra = 0;

  if (sup) {
    const supX = (width - sup.width) / 2;
    const supY = baseline - opHeight + 4 * sizeScale;
    parts.push(`<g transform="translate(${supX}, ${supY})">${sup.html}</g>`);
    topExtra = sup.height;
  }

  if (sub) {
    const subX = (width - sub.width) / 2;
    const subY = baseline + opDepth + 6 * sizeScale;
    parts.push(`<g transform="translate(${subX}, ${subY})">${sub.html}</g>`);
    bottomExtra = sub.height;
  }

  return {
    html: parts.join(''),
    width,
    height: opHeight + topExtra + bottomExtra,
    depth: opDepth + bottomExtra,
  };
}

// Combining-accent glyphs drawn above the base.
const ACCENT_GLYPHS: Record<string, string> = {
  hat: '^',
  widehat: '^',
  bar: '‾',
  overline: '‾',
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
const DELIMITER_GLYPHS: Record<string, string> = {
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

// Width in em-ish units for each spacing kind (codes 0–5 from the Rust IR).
const SPACING_WIDTHS: Record<number, number> = {
  0: 3,
  1: 4,
  2: 5,
  3: -3,
  4: 14,
  5: 28,
};

function accentLayout(accent: string, baseNode: MathNode, sizeScale: number): SvgLayout {
  const base = computeLayout(baseNode, sizeScale);
  const glyph = ACCENT_GLYPHS[accent] ?? '';
  const isUnder = accent === 'underline';
  const lineThick = 1 * sizeScale;
  const gap = 3 * sizeScale;

  if (accent === 'overline' || accent === 'bar' || accent === 'underline') {
    // Draw a rule above (or below) the base spanning its width.
    const y = isUnder ? base.height + gap : -gap;
    const rule = `<line x1="0" y1="${y}" x2="${base.width}" y2="${y}" stroke="currentColor" stroke-width="${lineThick}"/>`;
    return {
      html: base.html + rule,
      width: base.width,
      height: base.height + gap + lineThick,
      depth: isUnder ? base.depth + gap + lineThick : base.depth,
    };
  }

  // Centered combining glyph above the base.
  const accentText = `<text x="${base.width / 2}" y="${-gap + 2 * sizeScale}" text-anchor="middle" font-family="var(--font-sans, sans-serif)" font-size="${12 * sizeScale}px" fill="currentColor">${escapeXml(glyph)}</text>`;
  return {
    html: base.html + accentText,
    width: base.width,
    height: base.height + gap + 4 * sizeScale,
    depth: base.depth,
  };
}

function delimitedLayout(
  left: string,
  right: string,
  innerNode: MathNode,
  sizeScale: number,
): SvgLayout {
  const inner = computeLayout(innerNode, sizeScale);
  const leftGlyph = delimiterGlyph(left);
  const rightGlyph = delimiterGlyph(right);
  const delimW = 6 * sizeScale;
  const baseline = 12 * sizeScale;
  const fontSize = Math.max(inner.height, 16 * sizeScale);
  const leftW = leftGlyph ? delimW : 0;
  const rightW = rightGlyph ? delimW : 0;
  const parts: string[] = [];

  if (leftGlyph) {
    parts.push(delimText(leftGlyph, 0, baseline, fontSize));
  }
  parts.push(`<g transform="translate(${leftW}, 0)">${inner.html}</g>`);
  if (rightGlyph) {
    parts.push(delimText(rightGlyph, leftW + inner.width, baseline, fontSize));
  }

  return {
    html: parts.join(''),
    width: leftW + inner.width + rightW,
    height: inner.height,
    depth: inner.depth,
  };
}

function delimText(glyph: string, x: number, baseline: number, fontSize: number): string {
  return `<text x="${x}" y="${baseline}" font-family="var(--font-sans, sans-serif)" font-size="${fontSize}px" fill="currentColor">${escapeXml(glyph)}</text>`;
}

function delimiterGlyph(delim: string): string {
  if (delim in DELIMITER_GLYPHS) {
    return DELIMITER_GLYPHS[delim];
  }
  return delim;
}

function binomLayout(topNode: MathNode, bottomNode: MathNode, sizeScale: number): SvgLayout {
  const top = computeLayout(topNode, sizeScale * 0.85);
  const bottom = computeLayout(bottomNode, sizeScale * 0.85);
  const stackWidth = Math.max(top.width, bottom.width);
  const delimW = 6 * sizeScale;
  const width = stackWidth + delimW * 2;
  const baseline = 12 * sizeScale;
  const topX = delimW + (stackWidth - top.width) / 2;
  const bottomX = delimW + (stackWidth - bottom.width) / 2;
  const topY = -2 * sizeScale;
  const bottomY = top.height + 2 * sizeScale;
  const height = top.height + bottom.height + 4 * sizeScale;
  const fontSize = height;
  const html = [
    delimText('(', 0, baseline, fontSize),
    `<g transform="translate(${topX}, ${topY})">${top.html}</g>`,
    `<g transform="translate(${bottomX}, ${bottomY})">${bottom.html}</g>`,
    delimText(')', delimW + stackWidth, baseline, fontSize),
  ].join('');

  return { html, width, height, depth: height / 2 };
}

function spacingLayout(kind: number, sizeScale: number): SvgLayout {
  const width = (SPACING_WIDTHS[kind] ?? 0) * sizeScale;
  return { html: '', width: Math.max(width, 0), height: 1, depth: 0 };
}

function matrixLayout(kind: number, rows: MathNode[][], sizeScale: number): SvgLayout {
  const layout = tableLayout(rows, sizeScale, {
    colSpacing: 10,
    rowSpacing: 8,
    paddingX: 8,
    paddingY: 2,
    alignMode: 'center',
  });

  if (layout.width === 0 || layout.height === 0) {
    return layout;
  }

  const delimiters = matrixDelimiters(kind, layout.width, layout.height, sizeScale);
  return {
    ...layout,
    html: layout.html + delimiters,
  };
}

function alignLayout(rows: MathNode[][], sizeScale: number): SvgLayout {
  return tableLayout(rows, sizeScale, {
    colSpacing: 8,
    rowSpacing: 8,
    paddingX: 0,
    paddingY: 0,
    alignMode: 'alternating',
  });
}

function casesLayout(rows: MathNode[][], sizeScale: number): SvgLayout {
  const layout = tableLayout(rows, sizeScale, {
    colSpacing: 14,
    rowSpacing: 6,
    paddingX: 14,
    paddingY: 2,
    alignMode: 'left',
  });

  if (layout.width === 0 || layout.height === 0) {
    return layout;
  }

  const height = layout.height;
  const bracePath = `M ${10 * sizeScale},2 Q ${5 * sizeScale},2 ${5 * sizeScale},${height / 4} L ${5 * sizeScale},${height / 2 - 6 * sizeScale} Q ${5 * sizeScale},${height / 2} 1,${height / 2} Q ${5 * sizeScale},${height / 2} ${5 * sizeScale},${height / 2 + 6 * sizeScale} L ${5 * sizeScale},${(height * 3) / 4} Q ${5 * sizeScale},${height - 2} ${10 * sizeScale},${height - 2}`;
  const brace = `<path d="${bracePath}" fill="none" stroke="currentColor" stroke-width="${1.2 * sizeScale}" stroke-linecap="round" stroke-linejoin="round"/>`;

  return {
    ...layout,
    html: layout.html + brace,
  };
}

function tableLayout(rows: MathNode[][], sizeScale: number, options: TableLayoutOptions): SvgLayout {
  if (rows.length === 0) {
    return emptyLayout();
  }

  const colCount = Math.max(...rows.map((row) => row.length));
  const colWidths = new Array<number>(colCount).fill(0);
  const rowHeights = new Array<number>(rows.length).fill(0);
  const cellLayouts = rows.map((row, rowIndex) =>
    row.map((cell, colIndex) => {
      const layout = computeLayout(cell, sizeScale);
      colWidths[colIndex] = Math.max(colWidths[colIndex], layout.width);
      rowHeights[rowIndex] = Math.max(rowHeights[rowIndex], layout.height);
      return layout;
    }),
  );

  const colSpacing = options.colSpacing * sizeScale;
  const rowSpacing = options.rowSpacing * sizeScale;
  const paddingX = options.paddingX * sizeScale;
  const paddingY = options.paddingY * sizeScale;
  const colPositions = positions(colWidths, colSpacing, paddingX);
  const rowPositions = positions(rowHeights, rowSpacing, paddingY);
  const width = sum(colWidths) + Math.max(colCount - 1, 0) * colSpacing + paddingX * 2;
  const height = sum(rowHeights) + Math.max(rows.length - 1, 0) * rowSpacing + paddingY * 2;
  const parts: string[] = [];

  for (let rowIndex = 0; rowIndex < rows.length; rowIndex++) {
    for (let colIndex = 0; colIndex < rows[rowIndex].length; colIndex++) {
      const cell = cellLayouts[rowIndex][colIndex];
      const cellX = alignedCellX(colPositions[colIndex], colWidths[colIndex], cell.width, colIndex, options.alignMode);
      parts.push(`<g transform="translate(${cellX}, ${rowPositions[rowIndex]})">${cell.html}</g>`);
    }
  }

  return {
    html: parts.join(''),
    width,
    height,
    depth: height / 2,
  };
}

function alignedCellX(baseX: number, colWidth: number, cellWidth: number, colIndex: number, mode: TableLayoutOptions['alignMode']): number {
  if (mode === 'center') {
    return baseX + (colWidth - cellWidth) / 2;
  }
  if (mode === 'alternating' && colIndex % 2 === 0) {
    return baseX + (colWidth - cellWidth);
  }
  return baseX;
}

function matrixDelimiters(kind: number, width: number, height: number, sizeScale: number): string {
  const stroke = 1.2 * sizeScale;

  if (kind === 1) {
    return [
      `<path d="M 6,2 Q 2,${height / 2} 6,${height - 2}" fill="none" stroke="currentColor" stroke-width="${stroke}"/>`,
      `<path d="M ${width - 6},2 Q ${width - 2},${height / 2} ${width - 6},${height - 2}" fill="none" stroke="currentColor" stroke-width="${stroke}"/>`,
    ].join('');
  }
  if (kind === 2) {
    return [
      `<path d="M 6,2 L 2,2 L 2,${height - 2} L 6,${height - 2}" fill="none" stroke="currentColor" stroke-width="${stroke}"/>`,
      `<path d="M ${width - 6},2 L ${width - 2},2 L ${width - 2},${height - 2} L ${width - 6},${height - 2}" fill="none" stroke="currentColor" stroke-width="${stroke}"/>`,
    ].join('');
  }
  if (kind === 3) {
    return [
      `<line x1="3" y1="2" x2="3" y2="${height - 2}" stroke="currentColor" stroke-width="${stroke}"/>`,
      `<line x1="${width - 3}" y1="2" x2="${width - 3}" y2="${height - 2}" stroke="currentColor" stroke-width="${stroke}"/>`,
    ].join('');
  }
  if (kind === 4) {
    return [
      `<line x1="3" y1="2" x2="3" y2="${height - 2}" stroke="currentColor" stroke-width="${stroke}"/>`,
      `<line x1="6" y1="2" x2="6" y2="${height - 2}" stroke="currentColor" stroke-width="${stroke}"/>`,
      `<line x1="${width - 6}" y1="2" x2="${width - 6}" y2="${height - 2}" stroke="currentColor" stroke-width="${stroke}"/>`,
      `<line x1="${width - 3}" y1="2" x2="${width - 3}" y2="${height - 2}" stroke="currentColor" stroke-width="${stroke}"/>`,
    ].join('');
  }

  return '';
}

function inlineSpacing(node: MathNode, sizeScale: number): number {
  return (node.type === 'text' || node.type === 'symbol' ? 1 : 3) * sizeScale;
}

function positions(sizes: number[], spacing: number, start: number): number[] {
  const result: number[] = [];
  let current = start;

  for (const size of sizes) {
    result.push(current);
    current += size + spacing;
  }

  return result;
}

function sum(values: number[]): number {
  return values.reduce((total, value) => total + value, 0);
}

function emptyLayout(): SvgLayout {
  return { html: '', width: 0, height: 0, depth: 0 };
}

function escapeXml(str: string): string {
  return str
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&apos;');
}
