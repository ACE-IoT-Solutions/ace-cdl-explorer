<template>
  <section class="cdl-diagram">
    <nav aria-label="Diagram navigation"><button v-if="scene.scopePath.length" @click="$emit('back')">Back</button><button @click="fit">Fit</button><button aria-label="Zoom out" @click="zoom=Math.max(.1,zoom/1.25)">−</button><button aria-label="Zoom in" @click="zoom=Math.min(3,zoom*1.25)">+</button><span v-if="scene.omittedConnections">{{ scene.omittedConnections }} connections outside focus</span><slot name="toolbar"/></nav>
    <div ref="viewport" class="cdl-viewport" @pointerdown="pan" @wheel.ctrl.prevent="wheel">
      <div :style="{width:scene.width*zoom+'px',height:scene.height*zoom+'px'}"><div class="cdl-canvas" :style="{width:scene.width+'px',height:scene.height+'px',transform:`scale(${zoom})`}">
        <WireLayer :scene="scene" :color="color"/>
        <div v-for="card in scene.boundaryCards" :key="card.key" class="cdl-boundary" :style="{left:card.x+'px',top:card.y+'px'}">{{ card.direction==='input'?'IN':'OUT' }} · {{ card.port.label??card.port.name }}</div>
        <CdlNode v-for="node in scene.nodes" :key="node.id" :node="node" :selected="selection===node.id" :values="values" @select="$emit('select',$event)" @navigate="$emit('navigate',$event)"/>
      </div></div>
    </div>
    <slot name="details" :selection="selection"/>
  </section>
</template>
<script setup lang="ts">
import {ref} from 'vue'
import {type DiagramScene,type SignalValues} from '@ace-iot/cdl-diagram'
import WireLayer from './WireLayer.vue'
import CdlNode from './CdlNode.vue'
const props=withDefaults(defineProps<{scene:DiagramScene;selection?:string|null;values?:SignalValues;color?:(unit?:string)=>string}>(),{values:()=>({})})
defineEmits<{select:[id:string];navigate:[id:string];back:[]}>()
const viewport=ref<HTMLElement|null>(null),zoom=ref(1)
function fit(){if(viewport.value)zoom.value=Math.min(1,viewport.value.clientWidth/props.scene.width,viewport.value.clientHeight/props.scene.height);viewport.value?.scrollTo(0,0)}
function wheel(event:WheelEvent){zoom.value=Math.max(.1,Math.min(3,zoom.value*(event.deltaY>0?.9:1.1)))}
function pan(event:PointerEvent){
  if(event.button!==0||(event.target as HTMLElement).closest('button,article'))return
  const element=viewport.value;if(!element)return
  event.preventDefault()
  element.setPointerCapture(event.pointerId);let x=event.clientX,y=event.clientY
  const move=(e:PointerEvent)=>{element.scrollLeft-=e.clientX-x;element.scrollTop-=e.clientY-y;x=e.clientX;y=e.clientY}
  const stop=()=>{element.removeEventListener('pointermove',move);element.removeEventListener('pointerup',stop);element.removeEventListener('pointercancel',stop)}
  element.addEventListener('pointermove',move);element.addEventListener('pointerup',stop);element.addEventListener('pointercancel',stop)
}
defineExpose({fit})
</script>
<style scoped>
.cdl-diagram{--cdl-background:#171b24;--cdl-surface:#242a38;--cdl-text:#edf0f7;--cdl-muted:#aeb9ca;--cdl-border:#596278;--cdl-accent:#c1d301;color:var(--cdl-text);font:13px system-ui}
.cdl-diagram nav{display:flex;gap:6px;padding:8px}.cdl-diagram nav button{background:var(--cdl-surface);color:inherit;border:1px solid var(--cdl-border);border-radius:4px;padding:5px 12px;cursor:pointer}.cdl-viewport{overflow:auto;height:var(--cdl-height,600px);background:var(--cdl-background);touch-action:none;-webkit-user-select:none;user-select:none}.cdl-canvas{position:relative;transform-origin:0 0}.cdl-boundary{position:absolute;width:200px;height:22px;box-sizing:border-box;background:var(--cdl-surface);color:var(--cdl-text);border:1px solid var(--cdl-border);border-radius:5px;padding:2px 6px;font-size:11px;overflow:hidden;white-space:nowrap}
@media(prefers-reduced-motion:reduce){.cdl-diagram *{scroll-behavior:auto;transition:none}}
</style>
