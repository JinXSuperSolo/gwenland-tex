export enum OpCode {
    // Document opcodes.
    DOC_START = 0x01,
    HEADING = 0x02,
    PARAGRAPH = 0x03,
    LIST = 0x04,
    TEXT = 0x05,

    // Math opcodes (core).
    MATH_INLINE = 0x10,
    MATH_BLOCK = 0x11,
    MATH_TEXT = 0x1F,
    MATH_SYMBOL = 0x20,
    MATH_SUPERSCRIPT = 0x21,
    MATH_SUBSCRIPT = 0x22,
    MATH_FRACTION = 0x23,
    MATH_SQRT = 0x24,
    MATH_OPERATOR = 0x25,
    MATH_ROW = 0x26,
    MATH_NAMED_OP = 0x27,
    MATH_ACCENT = 0x28,
    MATH_STYLED = 0x29,
    MATH_DELIMITED = 0x2A,
    MATH_BINOM = 0x2B,
    MATH_SPACING = 0x2C,

    // Math opcodes (addons).
    MATH_MATRIX = 0x30,
    MATH_ALIGN = 0x31,
    MATH_CASES = 0x32,

    // Error opcodes.
    ERROR_WITH_HINT = 0xFE,
    ERROR = 0xFF,
}

export enum ErrorCode {
    InvalidUtf8 = 0,
    UnclosedMathInline = 1,
    UnclosedMathBlock = 2,
    MissingDenominator = 3,
    UnclosedGroup = 4,
    UnknownCommand = 5,
    UnexpectedEof = 6,
    UnsupportedEnvironment = 7,
    UnsupportedCommand = 8,
}

export enum AddonHint {
    None = 0,
    Matrix = 1,
    Align = 2,
    Cases = 3,
    Symbols = 4,
    Macros = 5,
}

const ADDON_NAMES: Partial<Record<AddonHint, string>> = {
    [AddonHint.Matrix]: 'matrix',
    [AddonHint.Align]: 'align',
    [AddonHint.Cases]: 'cases',
    [AddonHint.Symbols]: 'symbols',
    [AddonHint.Macros]: 'macros',
};

const TEXT_DECODER = new TextDecoder();

export class GLTeXError extends Error {
    readonly code: ErrorCode | number;
    readonly position: number;
    readonly suggestedAddon?: string;

    constructor(code: ErrorCode | number, position: number, hint = AddonHint.None) {
        const addon = hint !== AddonHint.None ? ADDON_NAMES[hint] : undefined;
        const msg = addon
            ? `Parse error code ${code} at position ${position}. Suggested addon: @gltex/addon-${addon}`
            : `Parse error code ${code} at position ${position}`;

        super(msg);
        this.name = 'GLTeXError';
        this.code = code;
        this.position = position;
        this.suggestedAddon = addon;
    }
}

export class IRDecodeError extends Error {
    readonly offset?: number;

    constructor(message: string, offset?: number) {
        super(offset === undefined ? message : `${message} at byte ${offset}`);
        this.name = 'IRDecodeError';
        this.offset = offset;
    }
}

export type MathNode =
    | { type: 'text'; value: string }
    | { type: 'symbol'; value: string }
    | { type: 'sup'; base: MathNode; sup: MathNode }
    | { type: 'sub'; base: MathNode; sub: MathNode }
    | { type: 'frac'; num: MathNode; den: MathNode }
    | { type: 'sqrt'; inner: MathNode }
    | { type: 'op'; op: string; sub?: MathNode; sup?: MathNode }
    | { type: 'row'; nodes: MathNode[] }
    | { type: 'namedop'; name: string }
    | { type: 'accent'; accent: string; base: MathNode }
    | { type: 'styled'; style: string; inner: MathNode }
    | { type: 'delimited'; left: string; right: string; inner: MathNode }
    | { type: 'binom'; top: MathNode; bottom: MathNode }
    | { type: 'spacing'; kind: number }
    | { type: 'matrix'; kind: number; rows: MathNode[][] }
    | { type: 'align'; rows: MathNode[][] }
    | { type: 'cases'; rows: MathNode[][] };

export type InlineNode =
    | { type: 'text'; value: string }
    | { type: 'math_inline'; expr: MathNode };

export type BlockNode =
    | { type: 'heading'; level: number; text: string }
    | { type: 'paragraph'; inlines: InlineNode[] }
    | { type: 'list'; items: InlineNode[][] }
    | { type: 'math_block'; expr: MathNode };

export type DocumentNode = {
    blocks: BlockNode[];
};

export class Decoder {
    private readonly view: DataView;
    private readonly buffer: Uint8Array;
    private pos = 0;

    constructor(buffer: Uint8Array) {
        this.buffer = buffer;
        this.view = new DataView(buffer.buffer, buffer.byteOffset, buffer.byteLength);
    }

    public decodeDocument(): DocumentNode {
        const start = this.readU8();

        if (start === OpCode.ERROR_WITH_HINT) {
            const code = this.readU8();
            const hint = this.readU8() as AddonHint;
            const pos = this.readU32();
            throw new GLTeXError(code, pos, hint);
        }

        if (start === OpCode.ERROR) {
            const code = this.readU8();
            const pos = this.readU32();
            throw new GLTeXError(code, pos);
        }

        if (start !== OpCode.DOC_START) {
            throw new IRDecodeError(`Invalid IR start opcode: ${start}`, 0);
        }

        const blockCount = this.readU32();
        const blocks: BlockNode[] = [];
        for (let i = 0; i < blockCount; i++) {
            blocks.push(this.decodeBlock());
        }

        this.ensureFullyRead();
        return { blocks };
    }

    private decodeBlock(): BlockNode {
        const op = this.readU8();
        switch (op) {
            case OpCode.HEADING:
                return { type: 'heading', level: this.readU8(), text: this.readString() };
            case OpCode.PARAGRAPH:
                return { type: 'paragraph', inlines: this.decodeInlineList() };
            case OpCode.LIST:
                return { type: 'list', items: this.decodeListItems() };
            case OpCode.MATH_BLOCK:
                return { type: 'math_block', expr: this.decodeMath() };
            default:
                throw new IRDecodeError(`Unknown block opcode: ${op}`, this.pos - 1);
        }
    }

    private decodeInline(): InlineNode {
        const op = this.readU8();
        switch (op) {
            case OpCode.TEXT:
                return { type: 'text', value: this.readString() };
            case OpCode.MATH_INLINE:
                return { type: 'math_inline', expr: this.decodeMath() };
            default:
                throw new IRDecodeError(`Unknown inline opcode: ${op}`, this.pos - 1);
        }
    }

    private decodeMath(): MathNode {
        const op = this.readU8();
        switch (op) {
            case OpCode.MATH_TEXT:
                return { type: 'text', value: this.readString() };
            case OpCode.MATH_SYMBOL:
                return { type: 'symbol', value: this.readString() };
            case OpCode.MATH_SUPERSCRIPT:
                return { type: 'sup', base: this.decodeMath(), sup: this.decodeMath() };
            case OpCode.MATH_SUBSCRIPT:
                return { type: 'sub', base: this.decodeMath(), sub: this.decodeMath() };
            case OpCode.MATH_FRACTION:
                return { type: 'frac', num: this.decodeMath(), den: this.decodeMath() };
            case OpCode.MATH_SQRT:
                return { type: 'sqrt', inner: this.decodeMath() };
            case OpCode.MATH_OPERATOR:
                return this.decodeOperator();
            case OpCode.MATH_ROW:
                return { type: 'row', nodes: this.decodeMathList() };
            case OpCode.MATH_NAMED_OP:
                return { type: 'namedop', name: this.readString() };
            case OpCode.MATH_ACCENT:
                return { type: 'accent', accent: this.readString(), base: this.decodeMath() };
            case OpCode.MATH_STYLED:
                return { type: 'styled', style: this.readString(), inner: this.decodeMath() };
            case OpCode.MATH_DELIMITED:
                return {
                    type: 'delimited',
                    left: this.readString(),
                    right: this.readString(),
                    inner: this.decodeMath(),
                };
            case OpCode.MATH_BINOM:
                return { type: 'binom', top: this.decodeMath(), bottom: this.decodeMath() };
            case OpCode.MATH_SPACING:
                return { type: 'spacing', kind: this.readU8() };
            case OpCode.MATH_MATRIX:
                return this.decodeMathTable('matrix');
            case OpCode.MATH_ALIGN:
                return this.decodeMathTable('align');
            case OpCode.MATH_CASES:
                return this.decodeMathTable('cases');
            default:
                throw new IRDecodeError(`Unknown math opcode: ${op}`, this.pos - 1);
        }
    }

    private decodeOperator(): MathNode {
        const op = this.readString();
        const hasSub = this.readU8() === 1;
        const sub = hasSub ? this.decodeMath() : undefined;
        const hasSup = this.readU8() === 1;
        const sup = hasSup ? this.decodeMath() : undefined;
        return { type: 'op', op, sub, sup };
    }

    private decodeMathTable(kind: 'matrix' | 'align' | 'cases'): MathNode {
        const matrixKind = kind === 'matrix' ? this.readU8() : undefined;
        const rows = this.decodeMathRows();

        if (kind === 'matrix') {
            return { type: 'matrix', kind: matrixKind ?? 0, rows };
        }
        if (kind === 'align') {
            return { type: 'align', rows };
        }
        return { type: 'cases', rows };
    }

    private decodeListItems(): InlineNode[][] {
        const itemCount = this.readU32();
        const items: InlineNode[][] = [];
        for (let i = 0; i < itemCount; i++) {
            items.push(this.decodeInlineList());
        }
        return items;
    }

    private decodeInlineList(): InlineNode[] {
        const count = this.readU32();
        const inlines: InlineNode[] = [];
        for (let i = 0; i < count; i++) {
            inlines.push(this.decodeInline());
        }
        return inlines;
    }

    private decodeMathList(): MathNode[] {
        const count = this.readU32();
        const nodes: MathNode[] = [];
        for (let i = 0; i < count; i++) {
            nodes.push(this.decodeMath());
        }
        return nodes;
    }

    private decodeMathRows(): MathNode[][] {
        const rowCount = this.readU32();
        const rows: MathNode[][] = [];
        for (let i = 0; i < rowCount; i++) {
            rows.push(this.decodeMathList());
        }
        return rows;
    }

    private readU8(): number {
        this.ensureAvailable(1);
        return this.buffer[this.pos++];
    }

    private readU32(): number {
        this.ensureAvailable(4);
        const val = this.view.getUint32(this.pos, true);
        this.pos += 4;
        return val;
    }

    private readString(): string {
        const len = this.readU32();
        this.ensureAvailable(len);
        const bytes = this.buffer.subarray(this.pos, this.pos + len);
        this.pos += len;
        return TEXT_DECODER.decode(bytes);
    }

    private ensureAvailable(byteLength: number): void {
        if (this.pos + byteLength > this.buffer.byteLength) {
            throw new IRDecodeError(`Unexpected end of GLTeX IR while reading ${byteLength} byte(s)`, this.pos);
        }
    }

    private ensureFullyRead(): void {
        if (this.pos !== this.buffer.byteLength) {
            const remaining = this.buffer.byteLength - this.pos;
            throw new IRDecodeError(`Unexpected trailing bytes in GLTeX IR: ${remaining}`, this.pos);
        }
    }
}
