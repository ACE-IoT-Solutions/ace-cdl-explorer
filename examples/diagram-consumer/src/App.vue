<template>
  <main :class="{light}">
    <h1>CDL package consumer</h1>
    <button @click="light=!light">Switch theme</button><button @click="load('/nested.json')">Load nested example</button><button @click="updateValues">Update live values</button>
    <p role="status">{{ status }}</p>
    <CdlDiagram v-if="scene" ref="viewer" :scene="scene" :selection="selected" :values="values" @select="selected=$event" @navigate="navigate" @back="scope=scope.slice(0,-1)">
      <template #details><p>Selection: {{ selected??'none' }}</p></template>
    </CdlDiagram>
  </main>
</template>
<script setup lang="ts">
import {computed,ref,shallowRef} from 'vue'
import {buildDiagram,type Block,type SignalValues} from '@ace-iot/cdl-diagram'
import {CdlDiagram} from '@ace-iot/cdl-diagram-vue'
import type {InspectionResult} from '@ace-iot/cdl-inspector'
const light=ref(false),status=ref('Loading inspection WASM in worker…'),selected=ref<string|null>(null),scope=ref<string[]>([]),values=ref<SignalValues>({}),model=shallowRef<Block>()
const scene=computed(()=>model.value?buildDiagram(model.value,{scopePath:scope.value}):null)
function navigate(id:string){const path=JSON.parse(id) as string[];scope.value=path.slice(1);selected.value=null}
function updateValues(){
  values.value=Object.fromEntries(scene.value?.nodes.flatMap(node=>[...node.inputs,...node.outputs].map((anchor,index)=>[anchor.id,{value:[0,false,[1,2],undefined][index%4],quality:index%5===0?'stale':'good',timestamp:0}]))??[])
}
async function load(url:string){
  const worker=new Worker(new URL('./inspect.worker.ts',import.meta.url),{type:'module'})
  worker.onmessage=(event:MessageEvent<InspectionResult>)=>{
    const result=event.data
    if(result.ok){model.value=result.model;scope.value=[];selected.value=null;status.value=`Inspected ${result.instances.length} instances · ${result.diagnostics.length} diagnostics`}
    else status.value=result.diagnostics.map(d=>d.message).join('\n')
    worker.terminate()
  }
  worker.onerror=event=>{status.value=event.message;worker.terminate()}
  try{const source=await(await fetch(new URL(url,window.location.href))).text();worker.postMessage(source)}
  catch(error){status.value=String(error);worker.terminate()}
}
load('/model.json')
</script>
<style scoped>
main{font:14px system-ui;padding:12px;background:#10141e;color:#edf0f7}main.light{background:#f5f7fb;color:#17202e}.light :deep(.cdl-diagram){--cdl-background:#f5f7fb;--cdl-surface:#fff;--cdl-text:#17202e;--cdl-muted:#4a5568;--cdl-border:#8794aa;--cdl-accent:#637300}button{margin:4px;padding:6px 10px}h1{font-size:20px}
</style>
