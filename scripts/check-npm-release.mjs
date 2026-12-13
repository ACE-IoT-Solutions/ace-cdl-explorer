// Verify the exact released tarballs through unauthenticated public registry reads.
import assert from 'node:assert/strict'
import {readFileSync,writeFileSync} from 'node:fs'
import {createHash} from 'node:crypto'
import {resolve} from 'node:path'
import {pathToFileURL} from 'node:url'
import {setTimeout as delay} from 'node:timers/promises'
const recordUrl=process.argv[2]?pathToFileURL(resolve(process.argv[2])):new URL('../docs/inspection-release-0.1.0.json',import.meta.url)
const release=JSON.parse(readFileSync(recordUrl,'utf8'))
for(const entry of release.npm){
 let metadata,archive
 for(let attempt=0;attempt<120;attempt++){
  const base=`https://registry.npmjs.org/${encodeURIComponent(entry.name)}`
  const response=await fetch(`${base}/${entry.version}`,{headers:{'cache-control':'no-cache'}})
  if(response.ok){
   const candidate=await response.json()
   const tarball=await fetch(candidate.dist.tarball)
   const packument=await fetch(base,{headers:{'cache-control':'no-cache'}})
   if(tarball.ok&&packument.ok){metadata=candidate;archive=Buffer.from(await tarball.arrayBuffer());break}
   for(const result of [tarball,packument])if(!result.ok&&result.status!==404)throw new Error(`Registry returned ${result.status} for ${entry.name}`)
  }else if(response.status!==404)throw new Error(`Registry returned ${response.status} for ${entry.name}`)
  if(attempt%6===0)console.log(`${entry.name}: waiting for public metadata and tarball availability`)
  await delay(10000)
 }
 assert(metadata&&archive,`${entry.name} is not yet publicly available; do not repeat the upload`)
 const sha256=createHash('sha256').update(archive).digest('hex')
 const filename=metadata.dist.tarball.split('/').at(-1)
 const expected=release.assets.find(asset=>asset.file===`${entry.name.replace(/^@/,'').replace('/','-')}-${entry.version}.tgz`)
 assert(expected,`No expected artifact for ${filename}`)
 assert.equal(sha256,expected.sha256,`${filename} differs from the tested GitHub release artifact`)
 assert.equal(createHash('sha1').update(archive).digest('hex'),metadata.dist.shasum)
 const [algorithm,base64]=metadata.dist.integrity.split('-')
 assert.equal(createHash(algorithm).update(archive).digest('base64'),base64)
 Object.assign(entry,{status:'published',url:`https://www.npmjs.com/package/${entry.name}/v/${entry.version}`,tarball:metadata.dist.tarball,integrity:metadata.dist.integrity,sha256,publicDownloadVerified:true})
 console.log(`${entry.name}@${entry.version}: public download and release checksum verified`)
}
writeFileSync(recordUrl,JSON.stringify(release,null,2)+'\n')
