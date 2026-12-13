<template>
  <svg class="cdl-wire-layer edge-layer" :width="scene.width" :height="scene.height" aria-hidden="true">
    <g v-for="(edge,index) in scene.visibleEdges" :key="index">
      <path :d="edge.path" fill="none" :stroke="color(edge.unit)" stroke-width="2.5" opacity=".9"/>
      <circle v-if="!edge.terminal" :cx="edge.x" :cy="edge.y" r="3" :fill="color(edge.unit)"/>
      <g v-if="edge.terminal" class="edge-terminal"><title>{{ edge.terminal.title }} · {{ edge.unit }}</title><rect :x="edge.terminal.x" :y="edge.terminal.y" width="28" height="18" rx="4"/><text :x="edge.terminal.x+14" :y="edge.terminal.y+12">{{ edge.terminal.direction }}</text></g>
    </g>
    <g v-for="(bridge,index) in scene.bridges" :key="`bridge-${index}`" class="wire-bridge">
      <circle :cx="bridge.x" :cy="bridge.y" r="7" fill="var(--cdl-background, #171b24)"/>
      <path :d="`M${bridge.x} ${bridge.y-7} C${bridge.x+8} ${bridge.y-7} ${bridge.x+8} ${bridge.y+7} ${bridge.x} ${bridge.y+7}`" fill="none" :stroke="color(bridge.unit)" stroke-width="2.5" opacity=".9"/>
    </g>
  </svg>
</template>
<script setup lang="ts">
import { signalColor, type DiagramScene } from '@ace-iot/cdl-diagram'
withDefaults(defineProps<{scene:DiagramScene;color?:(unit?:string)=>string}>(),{color:signalColor})
</script>
<style scoped>
.cdl-wire-layer{position:absolute;inset:0;overflow:visible;pointer-events:none}
.edge-terminal rect{fill:var(--cdl-surface,#2e3445);stroke:var(--cdl-muted,#9eabbc)}
.edge-terminal text{fill:var(--cdl-text,#edf0f7);font:9px sans-serif;text-anchor:middle}
</style>
