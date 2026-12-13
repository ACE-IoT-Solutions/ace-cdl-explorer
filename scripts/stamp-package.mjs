import {execFileSync} from 'node:child_process'
import {readFileSync,writeFileSync,existsSync} from 'node:fs'
const pkg=JSON.parse(readFileSync('package.json','utf8'))
if(!existsSync('dist/index.js')||!existsSync('dist/index.d.ts'))throw new Error('Build packages before packing')
if(pkg.name==='@ace-iot/cdl-inspector'&&!existsSync('wasm/cdl_inspect_bg.wasm'))throw new Error('Build inspection WASM before packing')
const git=args=>execFileSync('git',args,{encoding:'utf8'}).trim()
writeFileSync('dist/release.json',JSON.stringify({package:pkg.name,version:pkg.version,sourceCommit:git(['rev-parse','HEAD']),sourceDirty:!!git(['status','--porcelain']),viewSchemaVersion:1,geometryVersion:'explorer-1',symbolCatalogRevision:JSON.parse(readFileSync(new URL('../scripts/data/modelica-block-icons.json',import.meta.url),'utf8')).revision,licenseNotices:'THIRD_PARTY_NOTICES.md',runtimePathConvention:'cdl-exec-dot-v1'},null,2)+'\n')
