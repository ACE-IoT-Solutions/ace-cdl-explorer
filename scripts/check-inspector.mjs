import assert from 'node:assert/strict'
import {readFileSync,writeFileSync} from 'node:fs'
import {execFileSync} from 'node:child_process'
import {performance} from 'node:perf_hooks'
import {createInspector} from '../packages/inspector/dist/index.js'
import {buildDiagram,formatSignalValue} from '../packages/diagram/dist/index.js'
import {gzipSync} from 'node:zlib'
import os from 'node:os'
const wasm=readFileSync(new URL('../packages/inspector/wasm/cdl_inspect_bg.wasm',import.meta.url))
const start=performance.now(),inspector=await createInspector(wasm),initializationMs=performance.now()-start
const second=await createInspector(new WebAssembly.Module(wasm))
const evidence={node:process.version,platform:os.platform(),arch:os.arch(),cpu:os.cpus()[0]?.model,method:'Node performance.now; one cold initialization; one inspection/layout per fixture; 10000 telemetry formats; native/WASM deep equality',wasmBytes:wasm.length,wasmGzipBytes:gzipSync(wasm).length,initializationMs,functions:[]}
for(const id of ['ahu-1','vav-01','vav-02','vav-03']){
 const source=readFileSync(new URL(`../crates/cdl-inspect/tests/fixtures/bms/${id}.json`,import.meta.url),'utf8')
 const native=JSON.parse(execFileSync('cargo',['run','--quiet','-p','cdl-inspect','--example','inspect'],{input:source,maxBuffer:20*1024*1024}).toString())
 const t=performance.now(),result=inspector.inspectCxf(source),inspectionMs=performance.now()-t
 assert.deepEqual(result,native);assert.deepEqual(result,second.inspectCxf(source));assert.equal(result.ok,true)
 const l=performance.now(),scene=buildDiagram(result.model),layoutMs=performance.now()-l
 assert.deepEqual(scene,buildDiagram(result.model))
 for(const edge of scene.visibleEdges)for(const point of edge.points)assert(Number.isFinite(point.x)&&Number.isFinite(point.y))
 const snapshot=JSON.stringify(scene),u=performance.now()
 for(let i=0;i<10000;i++)formatSignalValue({value:i%2?false:0,quality:i%3?'good':'stale',timestamp:i})
 const telemetryFormat10000Ms=performance.now()-u
 assert.equal(JSON.stringify(scene),snapshot)
 evidence.functions.push({id,instances:result.instances.length,blocks:scene.nodes.length,connections:scene.visibleEdges.length,diagnostics:result.diagnostics.length,inspectionMs,layoutMs,telemetryFormat10000Ms})
}
for(const source of ['{}','{'])assert.deepEqual(inspector.inspectCxf(source),JSON.parse(execFileSync('cargo',['run','--quiet','-p','cdl-inspect','--example','inspect'],{input:source}).toString()))
writeFileSync(new URL('../docs/inspection-evidence.json',import.meta.url),JSON.stringify(evidence,null,2)+'\n')
console.log('Native/WASM parity and deterministic geometry passed for all four BMS functions.')
