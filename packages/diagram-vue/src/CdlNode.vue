<template>
  <article class="graph-node" :class="{selected,'cdl-node':!unstyled}" :style="{left:node.x+'px',top:node.y+'px',width:node.width+'px',minHeight:node.height+'px'}" tabindex="0" role="button" :aria-label="node.block.name" :aria-pressed="selected" @click="$emit('select',node.id)" @keydown.enter.stop.prevent="$emit('select',node.id)" @keydown.space.stop.prevent="$emit('select',node.id)">
    <slot name="header"><div class="cdl-head"><BlockSymbol :type="node.block.block_type" :composite="composite"/><strong>{{ node.block.name }}</strong><small>{{ node.block.block_type.split('.').at(-1) }}</small></div></slot>
    <slot name="ports"><div class="cdl-ports"><div v-for="direction in ['inputs','outputs'] as const" :key="direction" :class="direction"><button v-for="anchor in node[direction]" :key="anchor.id" :title="anchor.port.description" @click.stop="$emit('select',anchor.id)"><i/>{{ anchor.port.name }}<output :data-quality="values[anchor.id]?.quality ?? 'missing'">{{ formatSignalValue(values[anchor.id]) }}</output></button></div></div></slot>
    <slot name="footer"><div v-if="equations.length" class="cdl-equation">ƒ {{ equations[0] }}</div><button v-if="composite" class="cdl-open" @click.stop="$emit('navigate',node.id)">Open composite ↗</button></slot>
    <slot/>
  </article>
</template>
<script setup lang="ts">
import {computed} from 'vue'
import {blockEquations,formatSignalValue,type DiagramScene,type SignalValues} from '@ace-iot/cdl-diagram'
import BlockSymbol from './BlockSymbol.vue'
const props=withDefaults(defineProps<{node:DiagramScene['nodes'][number];selected?:boolean;unstyled?:boolean;values?:SignalValues}>(),{values:()=>({})})
defineEmits<{select:[id:string];navigate:[id:string]}>()
const composite=computed(()=>props.node.block.category==='composite'||!!props.node.block.blocks?.length)
const equations=computed(()=>blockEquations(props.node.block))
</script>
<style scoped>
.cdl-node{position:absolute;box-sizing:border-box;border:1px solid var(--cdl-border,#596278);border-radius:10px;background:var(--cdl-surface,#242a38);color:var(--cdl-text,#edf0f7);font:12px system-ui;text-align:left}
.cdl-node.selected,.cdl-node:focus-visible{outline:2px solid var(--cdl-accent,#c1d301);outline-offset:2px}
.cdl-head{height:59px;box-sizing:border-box;padding:8px;display:flex;align-items:center;gap:8px;overflow:hidden}.cdl-head strong{overflow:hidden;text-overflow:ellipsis}.cdl-head small{margin-left:auto;max-width:100px;overflow:hidden;color:var(--cdl-muted,#aeb9ca)}
.cdl-ports{display:flex;justify-content:space-between;padding-top:0}.cdl-ports>div{min-width:0;width:50%}.cdl-ports button{height:28px;position:relative;width:100%;border:0;background:transparent;color:inherit;display:flex;align-items:center;gap:5px;font:inherit;padding:0 8px}.cdl-ports .outputs button{justify-content:flex-end}.cdl-ports i{position:absolute;left:-4.5px;border-radius:50%;width:7px;height:7px;background:var(--cdl-accent,#c1d301)}.cdl-ports .outputs i{left:auto;right:-4.5px}.cdl-ports output{font-size:10px;overflow:hidden;text-overflow:ellipsis}.cdl-ports output[data-quality=stale]{opacity:.5}
.cdl-equation{height:38px;padding:8px;box-sizing:border-box;overflow:hidden;color:var(--cdl-muted,#aeb9ca)}.cdl-open{height:30px;width:100%;border:0;border-top:1px solid var(--cdl-border,#596278);background:transparent;color:inherit;cursor:pointer}
</style>
