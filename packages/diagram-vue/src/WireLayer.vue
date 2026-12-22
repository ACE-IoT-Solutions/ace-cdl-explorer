<template>
  <svg class="cdl-wire-layer edge-layer" :width="scene.width" :height="scene.height" aria-hidden="true">
    <defs>
      <mask v-for="{gaps,index} in gapMasks" :key="index" :id="`${maskId}-${index}`" maskUnits="userSpaceOnUse" x="0" y="0" :width="scene.width" :height="scene.height" style="mask-type:luminance">
        <rect :width="scene.width" :height="scene.height" fill="white"/>
        <circle v-for="(gap,gapIndex) in gaps" :key="gapIndex" :cx="gap.x" :cy="gap.y" r="7" fill="black"/>
      </mask>
    </defs>
    <g v-for="(edge,index) in scene.visibleEdges" :key="index">
      <path :d="edge.path" :mask="edgeGaps[index]?.length ? `url(#${maskId}-${index})` : undefined" fill="none" :stroke="color(edge.unit)" stroke-width="2.5" opacity=".9"/>
      <circle v-if="!edge.terminal" :cx="edge.x" :cy="edge.y" r="3" :fill="color(edge.unit)"/>
      <g v-if="edge.terminal" class="edge-terminal"><title>{{ edge.terminal.title }} · {{ edge.unit }}</title><rect :x="edge.terminal.x" :y="edge.terminal.y" width="28" height="18" rx="4"/><text :x="edge.terminal.x+14" :y="edge.terminal.y+12">{{ edge.terminal.direction }}</text></g>
    </g>
    <g v-for="(bridge,index) in scene.bridges" :key="`bridge-${index}`" class="wire-bridge">
      <path :d="`M${bridge.x} ${bridge.y-7} C${bridge.x+8} ${bridge.y-7} ${bridge.x+8} ${bridge.y+7} ${bridge.x} ${bridge.y+7}`" fill="none" stroke="var(--cdl-background, #171b24)" stroke-width="5.5"/>
      <path :d="`M${bridge.x} ${bridge.y-7} C${bridge.x+8} ${bridge.y-7} ${bridge.x+8} ${bridge.y+7} ${bridge.x} ${bridge.y+7}`" fill="none" :stroke="color(bridge.unit)" stroke-width="2.5" opacity=".9"/>
    </g>
  </svg>
</template>
<script setup lang="ts">
import { signalColor, type DiagramScene } from '@ace-iot/cdl-diagram'
import { computed, useId } from 'vue'
const props=withDefaults(defineProps<{scene:DiagramScene;color?:(unit?:string)=>string}>(),{color:signalColor})
const maskId=`wire-gap-${useId()}`
// Mask only vertical carriers, including overlapping branches of the same source.
// The horizontal signal remains visible through the center of the crossing.
const edgeGaps=computed(()=>props.scene.visibleEdges.map(edge=>props.scene.bridges.filter(bridge=>
  bridge.source===edge.source&&edge.points.some((end,index)=>{
    const start=edge.points[index-1]
    return start&&Math.abs(start.x-end.x)<.5&&Math.abs(start.x-bridge.x)<.5&&bridge.y>Math.min(start.y,end.y)+10&&bridge.y<Math.max(start.y,end.y)-10
  })
)))
const gapMasks=computed(()=>edgeGaps.value.flatMap((gaps,index)=>gaps.length?[{gaps,index}]:[]))
</script>
<style scoped>
.cdl-wire-layer{position:absolute;inset:0;overflow:visible;pointer-events:none}
.edge-terminal rect{fill:var(--cdl-surface,#2e3445);stroke:var(--cdl-muted,#9eabbc)}
.edge-terminal text{fill:var(--cdl-text,#edf0f7);font:9px sans-serif;text-anchor:middle}
</style>
