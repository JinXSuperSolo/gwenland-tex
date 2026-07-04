import { WasmEngine, Decoder } from '@gwenland/gltex';
import { renderHtml } from '@gwenland/gltex-render-html';

async function init() {
    let engine: WasmEngine;
    
    const wasmPresetSelect = document.getElementById('wasm-preset') as HTMLSelectElement;
    const wasmSizeEl = document.getElementById('wasm-size') as HTMLSpanElement;
    const editor = document.getElementById('editor') as HTMLTextAreaElement;
    const preview = document.getElementById('preview') as HTMLDivElement;
    const timeEl = document.getElementById('time') as HTMLSpanElement;
    const mathModeSelect = document.getElementById('math-mode') as HTMLSelectElement;

    async function loadEngine(presetFile: string) {
        try {
            engine = await WasmEngine.load(`/${presetFile}`);
            const res = await fetch(`/${presetFile}`);
            const buf = await res.arrayBuffer();
            wasmSizeEl.innerText = `WASM: ${(buf.byteLength / 1024).toFixed(1)} KB`;
            update();
        } catch (e: any) {
            preview.innerHTML = `<div style="color: red">Failed to load WASM preset ${presetFile}: ${e.toString()}</div>`;
        }
    }

    function update() {
        if (!engine) return;
        const text = editor.value;
        const mathFormat = mathModeSelect.value as 'html' | 'svg';
        const start = performance.now();
        
        try {
            const ir = engine.parse(text);
            const decoder = new Decoder(ir);
            const doc = decoder.decodeDocument();
            const html = renderHtml(doc, { mathFormat });
            preview.innerHTML = html;
        } catch (e: any) {
            preview.innerHTML = `<div style="color: red">${e.toString()}</div>`;
        }

        const end = performance.now();
        timeEl.innerText = `${(end - start).toFixed(2)} ms`;
    }

    editor.addEventListener('input', update);
    mathModeSelect.addEventListener('change', update);
    wasmPresetSelect.addEventListener('change', () => {
        loadEngine(wasmPresetSelect.value);
    });

    await loadEngine(wasmPresetSelect.value);
}

init();

