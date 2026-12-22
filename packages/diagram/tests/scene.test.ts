import assert from 'node:assert/strict'
import test from 'node:test'
import {buildDiagram,formatSignalValue,type Block} from '../src/index.js'
const graph:Block={name:'root',block_type:'Composite',category:'composite',inputs:[{name:'u',type:'Real'}],outputs:[{name:'y',type:'Real'}],blocks:[
 {name:'a',block_type:'Gain',inputs:[{name:'u',type:'Real'}],outputs:[{name:'y',type:'Real'}]},
 {name:'b',block_type:'Gain',inputs:[{name:'u',type:'Real'}],outputs:[{name:'y',type:'Real'}]},
 {name:'c',block_type:'Pre',inputs:[{name:'u',type:'Real'}],outputs:[{name:'y',type:'Real'}]}
],connections:[{from:'u',to:'a.u'},{from:'a.y',to:'b.u'},{from:'b.y',to:'c.u'},{from:'c.y',to:'a.u'},{from:'b.y',to:'y'}]}
test('deterministic finite scene preserves saved positions, original identities and source model',()=>{
 const before=JSON.stringify(graph),options={savedPositions:{a:{x:90,y:180}}},scene=buildDiagram(graph,options)
 assert.deepEqual(scene,buildDiagram(graph,options));assert.equal(JSON.stringify(graph),before)
 assert.equal(scene.nodes[0].x,90);assert.equal(scene.nodes[0].inputs[0].y,254)
 assert.equal(scene.visibleEdges.length,graph.connections!.length)
 for(const edge of scene.visibleEdges)for(const point of edge.points)assert(Number.isFinite(point.x)&&Number.isFinite(point.y))
 assert.equal(scene.nodes[1].outputs[0].id,JSON.stringify(['root','b','y']))
 assert.equal(scene.visibleEdges[1].sourceId,scene.nodes[0].outputs[0].id)
 assert.throws(()=>buildDiagram(graph,{savedPositions:{a:{x:Infinity,y:0}}}),/Non-finite/)
})
test('focused view reports omitted connections and keeps exact node identities',()=>{
 const complete=buildDiagram(graph),focused=buildDiagram(graph,{focusedInstanceId:complete.nodes[2].id})
 assert.equal(focused.omittedConnections,3);assert.equal(focused.visibleEdges.length,2)
 for(const node of focused.nodes)assert(complete.nodes.some(original=>original.id===node.id))
})
test('nested scope and direct boundary connections are preserved',()=>{
 const nested:Block={name:'outer',block_type:'Composite',blocks:[graph]}
 const scene=buildDiagram(nested,{scopePath:['root']});assert.equal(scene.nodes[0].id,JSON.stringify(['outer','root','a']))
 const direct=buildDiagram({...graph,blocks:[],connections:[{from:'u',to:'y'}]});assert.equal(direct.visibleEdges.length,1)
 assert.throws(()=>buildDiagram(nested,{scopePath:['missing']}),/Unknown diagram scope/)
})
test('telemetry preserves false, zero, arrays, missing and stale without geometry access',()=>{
 assert.equal(formatSignalValue({value:0}),'0');assert.equal(formatSignalValue({value:false}),'false')
 assert.equal(formatSignalValue({value:[false,0,[1,2]],quality:'stale'}),'[false,0,[1,2]]')
 assert.equal(formatSignalValue({value:0,quality:'missing'}),'—');assert.equal(formatSignalValue(),'—')
})

test('elementary roots render their real identity and typed array anchors',()=>{
 const scene=buildDiagram({name:'source',block_type:'Constant',outputs:[{name:'y',type:'Real',dimensions:[2]}]})
 assert.equal(scene.nodes.length,1);assert.equal(scene.nodes[0].id,JSON.stringify(['source']))
 assert.equal(scene.nodes[0].outputs[2].id,JSON.stringify(['source','y[2]']))
})

test('a vertical bridge keeps its own unit and color across a differently typed horizontal wire',()=>{
 const real={name:'y',type:'Real' as const,unit:'°C'},logical={name:'y',type:'Boolean' as const}
 const crossing:Block={name:'crossing',block_type:'Composite',category:'composite',blocks:[
  {name:'temperature',block_type:'Constant',outputs:[real]},
  {name:'enable',block_type:'Constant',outputs:[logical]},
  {name:'temperatureSink',block_type:'Gain',inputs:[{...real,name:'u'}]},
  {name:'enableSink',block_type:'Pre',inputs:[{...logical,name:'u'}]},
 ],connections:[{from:'temperature.y',to:'temperatureSink.u'},{from:'enable.y',to:'enableSink.u'}]}
 const positions={temperature:{x:0,y:0},enable:{x:300,y:100},temperatureSink:{x:800,y:300},enableSink:{x:1200,y:100}}
 for(const connections of [crossing.connections,[...crossing.connections!].reverse()]){
  const scene=buildDiagram({...crossing,connections},{savedPositions:positions})
  assert(scene.bridges.length>0,'fixture must contain a crossing')
  for(const bridge of scene.bridges){
   assert.equal(bridge.source,'temperature.y')
   assert.equal(bridge.unit,'°C')
   assert.equal(bridge.color,'#ff9d72')
  }
 }
})
