export type SignalValue = number | boolean | string | SignalValue[]
export interface SignalSample {value?:SignalValue;quality?:'good'|'missing'|'stale';timestamp?:number|string}
export type SignalValues = Readonly<Record<string,SignalSample|undefined>>
/** No wall clock or geometry dependencies; false and zero are valid samples. */
export function formatSignalValue(sample?:SignalSample):string {
  if(sample?.quality==='missing'||sample?.value===undefined)return '—'
  return Array.isArray(sample.value)?JSON.stringify(sample.value):String(sample.value)
}
