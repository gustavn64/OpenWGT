// What main.ts uses of widget.js, the module's wasm-bindgen glue
// (`wasm-bindgen --target web`), which tools/build-web.sh writes beside
// main.js: its default export loads and starts widget_bg.wasm.
export default function init(): Promise<unknown>;
