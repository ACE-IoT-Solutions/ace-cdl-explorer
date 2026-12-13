import { edgeEndpoints, layoutFor, type Block, type Connector } from './types.js'
import { expandedConnectors } from './arrayPorts.js'
import { blockEquations } from './blockHelp.js'
import { routeWirePoints, roundedWire, wireBridges, type GraphBox, type GraphPoint, type RoutedTrack } from './graphRouting.js'
import { resolveSignalUnits, signalColor } from './signalUnits.js'

export const geometryVersion = 'explorer-1'
export const geometryTolerance = 0.5
export interface DiagramOptions {
  scopePath?: string[]
  focusedInstanceId?: string
  savedPositions?: Record<string, GraphPoint>
}
export interface BrickView {key:string;direction:'input'|'output';port:Connector;x:number;y:number}
export interface VisibleEdge {id?:string;sourceId?:string;targetId?:string;path:string;points:GraphPoint[];source:string;unit:string;x:number;y:number;terminal?:{x:number;y:number;direction:string;title:string}}

/** CSS pixel coordinates; declaration order controls routing/array port order. */
export function buildDiagram(root:Block, options:DiagramOptions={}) {
  const scopePath=options.scopePath??[]
  let graph=root
  for(const name of scopePath){
    const child=graph.blocks?.find(block=>block.name===name)
    if(!child)throw new Error(`Unknown diagram scope: ${JSON.stringify(scopePath)}`)
    graph=child
  }
  const prefix=scopePath.length?`${scopePath.join('.')}.`:''
  const layout={...layoutFor(root),...options.savedPositions}
  for(const [key,point] of Object.entries(layout))if(!Number.isFinite(point.x)||!Number.isFinite(point.y))throw new Error(`Non-finite position: ${key}`)
  const brickBoundary=['BuildingController','VAVBoxController','AHUController','PlantDispatch'].includes(graph.block_type)||[...(graph.inputs??[]),...(graph.outputs??[])].some(port=>port.brick_class)
  const displayX=(name:string)=>(layout[`${prefix}${name}`]?.x??60)+(brickBoundary?240:0)
function portIndex(name:string,port:string,direction:'input'|'output'){
  const block=graph.blocks?.find(item=>item.name===name)
  const row=block?expandedConnectors(block,direction==='input'?block.inputs:block.outputs).findIndex(item=>item.name===port):0
  return Math.max(0,row)
}
function portY(name:string,port:string,direction:'input'|'output'){
  const top=layout[`${prefix}${name}`]?.y??80
  return top+74+portIndex(name,port,direction)*28
}
const boundaryCards:BrickView[]=(()=>{
  if(!brickBoundary)return []
  const nodes=new Set((graph.blocks??[]).map(block=>block.name))
  const grouped=new Map<string,{direction:'input'|'output';port:Connector;desired:number;x:number}>()
  for(const edge of graph.connections??[]){
    const [source,target]=edgeEndpoints(edge)
    const [from,fromPort]=source.split('.'),[to,toPort]=target.split('.')
    if(!nodes.has(from)&&nodes.has(to)){
      const key=`input:${source}`,desired=portY(to,toPort,'input')
      const port=expandedConnectors(graph,graph.inputs).find(item=>item.name===source)??{name:source,type:'Real' as const}
      const x=scopePath.length?40:Math.max(20,displayX(to)-250)
      const old=grouped.get(key)
      grouped.set(key,{direction:'input',port,desired:old?(old.desired+desired)/2:desired,x:old?Math.min(old.x,x):x})
    }
    if(nodes.has(from)&&!nodes.has(to)){
      const key=`output:${target}`,desired=portY(from,fromPort,'output')
      const port=expandedConnectors(graph,graph.outputs).find(item=>item.name===target)??{name:target,type:'Real' as const}
      const x=displayX(from)+330
      const old=grouped.get(key)
      grouped.set(key,{direction:'output',port,desired:old?(old.desired+desired)/2:desired,x:old?Math.max(old.x,x):x})
    }
  }
  const lanes=new Map<string,number>()
  return [...grouped.entries()].sort((a,b)=>a[1].desired-b[1].desired).map(([key,item])=>{
    const lane=`${item.direction}:${Math.round(item.x/20)}`,last=lanes.get(lane)??50
    const center=Math.max(item.desired,last+28)
    lanes.set(lane,center)
    return {key,direction:item.direction,port:item.port,x:item.x,y:center-11}
  })
})()
const signalUnits=resolveSignalUnits(graph)
let visibleEdges:VisibleEdge[]=(()=>{
  const nodes=new Map((graph.blocks??[]).map(block=>[block.name,block]))
  const cards=new Map(boundaryCards.map(card=>[card.key,card]))
  const boxes=new Map<string,GraphBox>((graph.blocks??[]).map(block=>{
    const top=layout[`${prefix}${block.name}`]?.y??80
    const rows=Math.max(expandedConnectors(block,block.inputs).length,expandedConnectors(block,block.outputs).length)
    return [block.name,{x:displayX(block.name),y:top,width:280,height:Math.max(140,68+rows*28+(block.category==='composite'?30:0)+(blockEquations(block).length?38:0))}]
  }))
  const obstacles=(exclude:string[],cardKey?:string):GraphBox[]=>[
    ...[...boxes].filter(([name])=>!exclude.includes(name)).map(([,box])=>box),
    ...boundaryCards.filter(card=>card.key!==cardKey).map(card=>({x:card.x,y:card.y,width:200,height:22})),
  ]
  const useTrackSpacing=(graph.connections?.length??0)<=60
  const tracks:RoutedTrack[]=[]
  const route=(start:GraphPoint,end:GraphPoint,source:string,unit:string,boxes:GraphBox[]=[],targetLane?:number):VisibleEdge=>{
    const points=routeWirePoints(start,end,{obstacles:boxes,targetLane:Math.abs(start.y-end.y)<96?targetLane:undefined,tracks:useTrackSpacing?tracks:undefined,source})
    if(useTrackSpacing)tracks.push({source,points})
    return {path:roundedWire(points),points,source,unit,x:end.x,y:end.y}
  }
  return (graph.connections??[]).map((edge,index):VisibleEdge|null=>{
    const [source,target]=edgeEndpoints(edge)
    const render=():VisibleEdge|null=>{
    const unit=signalUnits.get(target)??signalUnits.get(source)??'unspecified'
    const [from,fromPort]=source.split('.'),[to,toPort]=target.split('.')
    const nodeA=nodes.get(from),nodeB=nodes.get(to)
    if(!nodeA&&!nodeB){
      const y=80+index*28
      return {...route({x:88,y},{x:400,y},source,unit),terminal:{x:400,y:y-9,direction:'OUT',title:`Graph output: ${target}`}}
    }
    if(!nodeA&&nodeB){
      const end={x:displayX(to),y:portY(to,toPort,'input')}
      const card=cards.get(`input:${source}`)
      if(card){const start={x:card.x+201,y:card.y+11};return route(start,end,source,unit,obstacles([to],card.key))}
      const terminalX=Math.max(0,end.x-62),start={x:terminalX+28,y:end.y}
      return {...route(start,end,source,unit),terminal:{x:terminalX,y:end.y-9,direction:'IN',title:`Graph input: ${source}`}}
    }
    if(nodeA&&!nodeB){
      const start={x:displayX(from)+280,y:portY(from,fromPort,'output')}
      const card=cards.get(`output:${target}`)
      if(card){const end={x:card.x-1,y:card.y+11};return route(start,end,source,unit,obstacles([from],card.key))}
      const end={x:start.x+34,y:start.y}
      return {...route(start,end,source,unit),terminal:{x:end.x,y:end.y-9,direction:'OUT',title:`Graph output: ${target}`}}
    }
    const start={x:displayX(from)+280,y:portY(from,fromPort,'output')}
    const end={x:displayX(to),y:portY(to,toPort,'input')}
    const targetLane=end.x-24-portIndex(to,toPort,'input')*16
    return route(start,end,source,unit,obstacles([from,to]),targetLane)
    }
    const rendered=render()
    const endpointId=(endpoint:string)=>JSON.stringify([root.name,...scopePath,...(nodes.has(endpoint.split('.')[0])?[endpoint.split('.')[0],endpoint.slice(endpoint.indexOf('.')+1)]:[endpoint])])
    return rendered?{...rendered,id:`${JSON.stringify([root.name,...scopePath])}/connection/${index}`,sourceId:endpointId(source),targetId:endpointId(target)}:null
  }).filter((edge):edge is VisibleEdge=>edge!==null)
})()
const visibleUnits=[...new Set(visibleEdges.map(edge=>edge.unit))].sort()
const makeBridges=(edges:VisibleEdge[])=>wireBridges(edges).map(bridge=>{
  const horizontal=edges.find(edge=>edge.points.some((point,index)=>{
    const next=edge.points[index+1]
    return next&&Math.abs(point.y-next.y)<.5&&Math.abs(point.y-bridge.y)<.5&&bridge.x>Math.min(point.x,next.x)&&bridge.x<Math.max(point.x,next.x)
  }))
  return {...bridge,unit:horizontal?.unit,color:signalColor(horizontal?.unit)}
})
let bridges=makeBridges(visibleEdges)

  let nodes=(graph.blocks??[]).map(block=>({
    id:JSON.stringify([root.name,...scopePath,block.name]), block,
    x:displayX(block.name),y:layout[`${prefix}${block.name}`]?.y??80,
    width:280,height:Math.max(140,68+Math.max(expandedConnectors(block,block.inputs).length,expandedConnectors(block,block.outputs).length)*28+(block.category==='composite'?30:0)+(blockEquations(block).length?38:0)),
    inputs:expandedConnectors(block,block.inputs).map(port=>({port,id:JSON.stringify([root.name,...scopePath,block.name,port.name]),x:displayX(block.name),y:portY(block.name,port.name,'input')})),
    outputs:expandedConnectors(block,block.outputs).map(port=>({port,id:JSON.stringify([root.name,...scopePath,block.name,port.name]),x:displayX(block.name)+280,y:portY(block.name,port.name,'output')})),
  }))
  if(!nodes.length&&graph.category!=='composite'){
    const x=60,y=80,identity=[root.name,...scopePath]
    const anchors=(ports:Connector[]|undefined,direction:'input'|'output')=>expandedConnectors(graph,ports).map((port,index)=>({port,id:JSON.stringify([...identity,port.name]),x:direction==='input'?x:x+280,y:y+74+index*28}))
    const inputs=anchors(graph.inputs,'input'),outputs=anchors(graph.outputs,'output')
    nodes=[{id:JSON.stringify(identity),block:graph,x,y,width:280,height:Math.max(140,68+Math.max(inputs.length,outputs.length)*28+(blockEquations(graph).length?38:0)),inputs,outputs}]
  }
  let omittedConnections=0
  if(options.focusedInstanceId){
    const focus=nodes.find(node=>node.id===options.focusedInstanceId)
    if(!focus)throw new Error(`Unknown focus instance: ${options.focusedInstanceId}`)
    const connected=new Set([focus.block.name])
    const keep=new Set((graph.connections??[]).flatMap((edge,index)=>{
      const [a,b]=edgeEndpoints(edge).map(endpoint=>endpoint.split('.')[0])
      if(a!==focus.block.name&&b!==focus.block.name)return []
      connected.add(a);connected.add(b);return [index]
    }))
    const previous=visibleEdges.length
    visibleEdges=visibleEdges.filter(edge=>keep.has(Number(edge.id?.split('/').at(-1))))
    omittedConnections=previous-visibleEdges.length
    nodes=nodes.filter(node=>connected.has(node.block.name))
    bridges=makeBridges(visibleEdges)
  }
  const width=Math.max(900,...nodes.map(node=>node.x+390),...boundaryCards.map(card=>card.x+240))
  const height=Math.max(660,...nodes.map(node=>node.y+Math.max(350,120+Math.max(node.inputs.length,node.outputs.length)*28)),...boundaryCards.map(card=>card.y+80))
  return {geometryVersion,scopePath:[...scopePath],graph,nodes,omittedConnections,boundaryCards,visibleEdges,visibleUnits,bridges,width,height}
}
export type DiagramScene=ReturnType<typeof buildDiagram>
