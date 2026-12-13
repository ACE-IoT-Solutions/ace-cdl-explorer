import {createInspector} from '@ace-iot/cdl-inspector'
const inspector=createInspector()
self.onmessage=async(event:MessageEvent<string>)=>{
  try {self.postMessage((await inspector).inspectCxf(event.data))}
  catch(error){self.postMessage({ok:false,diagnostics:[{message:String(error)}]})}
}
