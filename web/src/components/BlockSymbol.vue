<template><SharedSymbol :type="type" :composite="composite"/></template>
<script setup lang="ts">
import {BlockSymbol as SharedSymbol} from '@ace-iot/cdl-diagram-vue'
defineProps<{type:string;composite?:boolean}>()
</script>
<style>
.palette-item .block-symbol { width: 30px; height: 30px; color: var(--ace-primary); }
.graph-node .node-head { padding-left: 3.65rem; }
.node-head > .block-symbol { position: absolute; top: .45rem; left: .55rem; --block-symbol-surface: #2e3445; }
.node-head > span:first-of-type { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.block-glossary-heading > .block-symbol { width: 52px; height: 52px; margin-bottom: .65rem; }
</style>
