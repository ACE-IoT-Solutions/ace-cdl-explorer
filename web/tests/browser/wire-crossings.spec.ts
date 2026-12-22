import { expect, test } from '@playwright/test'
import { fileURLToPath } from 'node:url'

test('loopovers preserve signal colors and horizontal continuity across nearby wires and shared branches',async({page})=>{
  await page.goto('/')
  const componentUrl=`/@fs${fileURLToPath(new URL('../../../packages/diagram-vue/src/WireLayer.vue',import.meta.url))}`
  const result=await page.evaluate(async(componentUrl)=>{
    // Use the component's Vue runtime so this also checks real SVG masks and useId.
    const componentText=await (await fetch(componentUrl)).text()
    const vueUrl=componentText.match(/from "([^"]*\/vue\.js[^\"]*)"/)![1]
    const {createApp,h}=await import(vueUrl)
    const {default:WireLayer}=await import(componentUrl)
    const edge=(source:string,unit:string,points:{x:number;y:number}[])=>({source,unit,points,path:points.map((p,i)=>`${i?'L':'M'}${p.x} ${p.y}`).join(' '),x:points.at(-1)!.x,y:points.at(-1)!.y})
    const scene={width:160,height:120,visibleEdges:[
      edge('temperature','°C',[{x:40,y:10},{x:40,y:110}]),
      edge('temperature','°C',[{x:40,y:10},{x:40,y:100},{x:140,y:100}]),
      edge('enable','Boolean',[{x:10,y:50},{x:150,y:50}]),
      edge('mode','Integer',[{x:10,y:70},{x:150,y:70}]),
      edge('flow','flow',[{x:58,y:10},{x:58,y:110}]),
    ],bridges:[
      {x:40,y:50,source:'temperature',unit:'°C'},
      {x:40,y:70,source:'temperature',unit:'°C'},
      {x:58,y:50,source:'flow',unit:'flow'},
      {x:58,y:70,source:'flow',unit:'flow'},
    ]}
    const host=document.createElement('div')
    document.body.replaceChildren(host)
    const palette:Record<string,string>={'°C':'#ff0000',Boolean:'#00ff00',Integer:'#0000ff',flow:'#00ffff'}
    createApp({render:()=>h('div',[0,1].map(()=>h(WireLayer,{scene,color:(unit:string)=>palette[unit]})))}).mount(host)
    const svgs=Array.from(host.querySelectorAll('svg'))
    const ids=Array.from(host.querySelectorAll('mask')).map(mask=>mask.id)
    const svg=svgs[0]
    svg.setAttribute('xmlns','http://www.w3.org/2000/svg')
    const image=new Image()
    image.src=URL.createObjectURL(new Blob([svg.outerHTML],{type:'image/svg+xml'}))
    await image.decode()
    const canvas=document.createElement('canvas')
    canvas.width=160;canvas.height=120
    const ctx=canvas.getContext('2d')!
    ctx.drawImage(image,0,0)
    URL.revokeObjectURL(image.src)
    const pixel=(x:number,y:number)=>Array.from(ctx.getImageData(x,y,1,1).data)
    return {ids,colors:Array.from(svg.querySelectorAll('.wire-bridge path:last-child')).map(path=>path.getAttribute('stroke')),
      horizontal:[pixel(40,50),pixel(40,70),pixel(58,50),pixel(58,70)],
      vertical:[pixel(40,30),pixel(58,30)],gap:pixel(40,46),bump:pixel(46,49)}
  },componentUrl)
  expect(result.ids).toHaveLength(6)
  expect(new Set(result.ids).size).toBe(result.ids.length)
  expect(result.colors).toEqual(['#ff0000','#ff0000','#00ffff','#00ffff'])
  for(const [index,pixel] of result.horizontal.entries()){
    expect(pixel[index%2===0?1:2]).toBeGreaterThan(240)
    expect(pixel[3]).toBeGreaterThan(200)
  }
  expect(result.vertical[0][0]).toBe(255)
  expect(result.vertical[1].slice(0,3)).toEqual([0,255,255])
  expect(result.gap[3]).toBe(0)
  expect(result.bump[0]).toBeGreaterThan(200)
})
