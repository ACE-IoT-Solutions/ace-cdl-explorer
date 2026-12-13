// Put wasm-bindgen's module-local state inside a per-caller closure. No eval,
// blobs, global caches or URL query tricks; the generated ABI remains authoritative.
import {readFileSync,writeFileSync,rmSync} from 'node:fs'
const file=new URL('../packages/inspector/wasm/cdl_inspect.js',import.meta.url)
let source=readFileSync(file,'utf8')
if(!source.includes('export { initSync, __wbg_init as default };'))throw new Error('Review changed wasm-bindgen loader shape')
source=source.replace('export { initSync, __wbg_init as default };','').replace(/^export /gm,'')
writeFileSync(new URL('../packages/inspector/wasm/factory.js',import.meta.url),
  `// Generated from wasm-bindgen web glue. Do not edit.\nexport function createBindings() {\n${source}\nreturn {init:__wbg_init,inspect:inspect_cxf_json,catalog:inspection_catalog};\n}\n`)
writeFileSync(new URL('../packages/inspector/wasm/factory.d.ts',import.meta.url),`
export function createBindings(): {
  init(input: {module_or_path: URL | string | Response | BufferSource | WebAssembly.Module}): Promise<unknown>;
  inspect(source:string):string;
  catalog():string;
};
`)

// wasm-pack writes an ignore-all file; npm must include the built browser assets.
rmSync(new URL('../packages/inspector/wasm/.gitignore',import.meta.url),{force:true})
