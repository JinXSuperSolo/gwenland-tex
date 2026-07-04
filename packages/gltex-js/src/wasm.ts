import { Decoder, type DocumentNode } from './decoder.js';

interface GltexWasmExports extends WebAssembly.Exports {
    memory: WebAssembly.Memory;
    gltex_alloc(len: number): number;
    gltex_dealloc(ptr: number, cap: number): void;
    gltex_parse(ptr: number, len: number): number;
    gltex_get_output_len(): number;
}

const TEXT_ENCODER = new TextEncoder();

export class WasmEngine {
    private readonly wasm: GltexWasmExports;
    private readonly memory: WebAssembly.Memory;

    constructor(instance: WebAssembly.Instance) {
        this.wasm = getGltexExports(instance);
        this.memory = this.wasm.memory;
    }

    public static async load(url: string | URL | Request): Promise<WasmEngine> {
        const response = await fetch(url);
        if (!response.ok) {
            throw new Error(`Failed to load GLTeX WASM: ${response.status} ${response.statusText}`);
        }

        const bytes = await response.arrayBuffer();
        return WasmEngine.instantiate(bytes);
    }

    public static async instantiate(bytes: BufferSource): Promise<WasmEngine> {
        const { instance } = await WebAssembly.instantiate(bytes, {});
        return new WasmEngine(instance);
    }

    public parse(input: string): Uint8Array {
        const bytes = TEXT_ENCODER.encode(input);
        const ptr = this.wasm.gltex_alloc(bytes.byteLength);
        if (bytes.byteLength > 0 && ptr === 0) {
            throw new Error(`GLTeX WASM allocation failed for ${bytes.byteLength} byte(s)`);
        }

        try {
            new Uint8Array(this.memory.buffer).set(bytes, ptr);

            const outPtr = this.wasm.gltex_parse(ptr, bytes.byteLength);
            const outLen = this.wasm.gltex_get_output_len();
            if (outLen > 0 && outPtr === 0) {
                throw new Error('GLTeX WASM returned a null output pointer');
            }

            const outArray = new Uint8Array(this.memory.buffer, outPtr, outLen);
            return new Uint8Array(outArray);
        } finally {
            this.wasm.gltex_dealloc(ptr, bytes.byteLength);
        }
    }

    public parseDocument(input: string): DocumentNode {
        return new Decoder(this.parse(input)).decodeDocument();
    }
}

function getGltexExports(instance: WebAssembly.Instance): GltexWasmExports {
    const exports = instance.exports as Partial<GltexWasmExports>;
    const missing = [
        'memory',
        'gltex_alloc',
        'gltex_dealloc',
        'gltex_parse',
        'gltex_get_output_len',
    ].filter((key) => !(key in exports));

    if (missing.length > 0) {
        throw new Error(`Invalid GLTeX WASM module. Missing export(s): ${missing.join(', ')}`);
    }

    return exports as GltexWasmExports;
}
