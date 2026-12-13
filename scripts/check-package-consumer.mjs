// Install real npm tarballs in a temporary project outside the repository, build
// production assets, then exercise worker WASM and the viewer in Chromium.
import assert from 'node:assert/strict'
import {mkdtempSync,cpSync,readFileSync,writeFileSync,rmSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join,resolve} from 'node:path'
import {execFileSync} from 'node:child_process'
import {createRequire} from 'node:module'
import {chromium} from '@playwright/test'
const root=resolve(import.meta.dirname,'..'),temporary=mkdtempSync(join(tmpdir(),'cdl-consumer-'))
const command=(cmd,args,cwd=root)=>execFileSync(cmd,args,{cwd,encoding:'utf8',stdio:['ignore','pipe','pipe'],maxBuffer:10*1024*1024})
const registryMode=process.argv.includes('--registry')
let server,browser
try {
 const packages=[]
 for(const folder of ['diagram','diagram-vue','inspector']){
  if(registryMode){
   const local=JSON.parse(readFileSync(join(root,'packages',folder,'package.json'),'utf8'))
   const published=JSON.parse(command('npm',['view',`${local.name}@${local.version}`,'--json']))
   assert.equal(published.version,local.version)
   packages.push({name:published.name,version:published.version,integrity:published.dist.integrity,tarball:`${published.name}@${published.version}`})
   continue
  }
  const result=JSON.parse(command('npm',['pack',`./packages/${folder}`,'--pack-destination',temporary,'--json']))[0]
  for(const file of result.files)assert(!file.path.includes('node_modules'))
  packages.push({name:result.name,version:result.version,packedBytes:result.size,unpackedBytes:result.unpackedSize,tarball:join(temporary,result.filename)})
 }
 const app=join(temporary,'app');cpSync(join(root,'examples/diagram-consumer'),app,{recursive:true,filter:source=>!source.includes('node_modules')&&!source.includes('/dist')})
 command('npm',['install','--no-audit','--no-fund',...packages.map(p=>p.tarball)],app)
 command('npm',['run','build'],app)
 const require=createRequire(join(app,'package.json'))
 const {preview}=await import(require.resolve('vite'))
 server=await preview({root:app,preview:{host:'127.0.0.1',port:0}})
 const port=server.httpServer.address().port
 browser=await chromium.launch({headless:true})
 const page=await browser.newPage({viewport:{width:1100,height:800}}),errors=[]
 page.on('pageerror',error=>errors.push(error.message))
 const started=performance.now()
 await page.goto(`http://127.0.0.1:${port}`)
 await page.getByRole('status').filter({hasText:'Inspected'}).waitFor()
 const workerLoadAndInspectionMs=performance.now()-started
 const anchorsMatch=await page.locator('.cdl-node').evaluateAll(nodes=>nodes.every(node=>{
   const box=node.getBoundingClientRect()
   return ['inputs','outputs'].every(direction=>[...node.querySelectorAll(`.${direction} button`)].every((button,index)=>{
     const dot=button.querySelector('i').getBoundingClientRect()
     return Math.abs(dot.y+dot.height/2-(box.y+74+index*28))<=.5&&Math.abs(dot.x+dot.width/2-(direction==='inputs'?box.x:box.right))<=.5
   }))
 }))
 assert(anchorsMatch,'Viewer connector dots must coincide with upstream scene anchors')
 const bridgeColorsMatch=await page.locator('.edge-layer').evaluate(svg=>{
  const wires=[...svg.querySelectorAll(':scope > g:not(.wire-bridge) > path')]
  const bridges=[...svg.querySelectorAll('.wire-bridge')]
  return bridges.length>0&&bridges.every(bridge=>{
   const circle=bridge.querySelector('circle'),bump=bridge.querySelector('path')
   const x=Number(circle.getAttribute('cx')),y=Number(circle.getAttribute('cy'))
   const vertical=wires.find(path=>path.isPointInStroke(new DOMPoint(x,y-8))&&path.isPointInStroke(new DOMPoint(x,y+8)))
   return vertical&&getComputedStyle(bump).stroke===getComputedStyle(vertical).stroke&&getComputedStyle(bump).opacity===getComputedStyle(vertical).opacity
  })
 })
 assert(bridgeColorsMatch,'Bridge strokes must keep the color and opacity of their vertical wire')
 // Start a real drag on a boundary label: it should pan, never select text,
 // including when pointer capture carries the drag outside the viewport.
 const viewport=page.locator('.cdl-viewport')
 const boundary=page.locator('.cdl-boundary').first()
 await boundary.scrollIntoViewIfNeeded()
 await page.evaluate(()=>window.getSelection()?.removeAllRanges())
 const label=await boundary.boundingBox();assert(label)
 const panBefore=await viewport.evaluate(element=>({x:element.scrollLeft,y:element.scrollTop}))
 await page.mouse.move(label.x+10,label.y+label.height/2)
 await page.mouse.down()
 await page.mouse.move(label.x-110,label.y-70,{steps:12})
 await page.mouse.up()
 const panAfter=await viewport.evaluate(element=>({x:element.scrollLeft,y:element.scrollTop}))
 assert(panAfter.x>panBefore.x||panAfter.y>panBefore.y,'Dragging must pan the diagram')
 assert.equal(await page.evaluate(()=>window.getSelection()?.toString()??''),'','Panning must not select diagram text')
 // Dragging directly across a block title also must not start text selection.
 const title=page.locator('.cdl-node strong').first()
 await title.scrollIntoViewIfNeeded()
 const titleBox=await title.boundingBox();assert(titleBox)
 await page.mouse.move(titleBox.x+2,titleBox.y+titleBox.height/2)
 await page.mouse.down()
 await page.mouse.move(titleBox.x+titleBox.width-2,titleBox.y+titleBox.height/2,{steps:10})
 await page.mouse.up()
 assert.equal(await page.evaluate(()=>window.getSelection()?.toString()??''),'','Block labels must not become text selections')
 await page.locator('.cdl-node').first().focus();await page.keyboard.press('Enter')
 await page.getByText(/Selection: \[/).waitFor()
 const before=await page.locator('.cdl-canvas').evaluate(element=>({style:element.getAttribute('style'),paths:[...element.querySelectorAll('path')].map(p=>p.getAttribute('d')),selection:element.querySelector('.selected')?.getAttribute('aria-label')}))
 const updateStart=performance.now()
 for(let i=0;i<10;i++)await page.getByRole('button',{name:'Update live values'}).click()
 const telemetry10UpdatesMs=performance.now()-updateStart
 const after=await page.locator('.cdl-canvas').evaluate(element=>({style:element.getAttribute('style'),paths:[...element.querySelectorAll('path')].map(p=>p.getAttribute('d')),selection:element.querySelector('.selected')?.getAttribute('aria-label')}))
 assert.deepEqual(before,after)
 assert(await page.locator('output').filter({hasText:/^(false|0)$/}).count()>0)
 await page.getByRole('button',{name:'Switch theme'}).click()
 assert.equal(await page.locator('.cdl-viewport').evaluate(element=>getComputedStyle(element).backgroundColor),'rgb(245, 247, 251)')
 await page.setViewportSize({width:375,height:700});await page.emulateMedia({reducedMotion:'reduce'});await page.getByRole('button',{name:'Fit',exact:true}).click()
 await page.getByRole('button',{name:'Load nested example'}).click()
 await page.getByRole('status').filter({hasText:'Inspected 3 instances'}).waitFor()
 await page.getByRole('button',{name:'Open composite'}).click()
 await page.getByRole('button',{name:'Back',exact:true}).waitFor()
 await page.locator('.cdl-node').filter({hasText:'gain'}).waitFor()
 await page.getByRole('button',{name:'Back',exact:true}).click()
 await page.getByRole('button',{name:'Open composite'}).waitFor()
 assert.deepEqual(errors,[])
 const evidence={browser:browser.version(),method:`Production Vite build installed from ${registryMode?'npm registry packages':'npm tarballs'} outside source tree. Chromium worker initialization, keyboard selection, bridge stroke colors, drag panning without text selection, 10 telemetry updates, theme, narrow viewport and reduced motion.`,workerLoadAndInspectionMs,telemetry10UpdatesMs,packages:packages.map(({tarball,...record})=>record)}
 writeFileSync(join(root,registryMode?'docs/registry-consumer-evidence.json':'docs/consumer-evidence.json'),JSON.stringify(evidence,null,2)+'\n')
 console.log(`Clean ${registryMode?'registry':'tarball'} consumer: production worker WASM, bridge colors, panning without text selection, keyboard selection, stable telemetry geometry/camera, themes and narrow viewport passed.`)
}finally{
 await browser?.close();server?.httpServer.close();rmSync(temporary,{recursive:true,force:true})
}
