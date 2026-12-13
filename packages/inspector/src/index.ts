// This closure is regenerated from wasm-bindgen, preserving its ABI and isolating
// each caller's WASM memory. The host owns original CXF bytes and provenance.
import {createBindings} from '../wasm/factory.js'
export interface InspectionDiagnostic {code:string;severity:'error'|'warning';source:string;path:string;message:string}
export type JsonValue = null|boolean|number|string|JsonValue[]|{[key:string]:JsonValue}
export interface SourceMeta {label:string|null;description:string|null;annotations:Record<string,JsonValue>}
export type ScalarType = 'Real'|'Integer'|'Boolean'|'String'|{Enumeration:string}
export type DeclaredValue = {type:'real'|'integer';value:number}|{type:'boolean';value:boolean}|{type:'string'|'enum'|'expr';value:string}|{type:'array';value:DeclaredValue[]}
export interface Units {unit:string|null;display_unit:string|null;quantity_kind:string|null}
export type Dimension = {Size:number}|{Expr:string}
export interface ConnectorDeclaration {name:string;direction:'Input'|'Output';data_type:ScalarType;units:Units;dimensions:Dimension[];required:boolean;meta:SourceMeta}
export interface ParameterDeclaration {name:string;data_type:ScalarType;default:DeclaredValue|null;units:Units;min:DeclaredValue|null;max:DeclaredValue|null;dimensions:Dimension[];meta:SourceMeta}
export interface InstanceDeclaration {name:string;class:string;assignments:{name:string;value:DeclaredValue;meta:SourceMeta}[];connectors:ConnectorDeclaration[];parameters:ParameterDeclaration[];meta:SourceMeta}
export interface Endpoint {instance:string|null;connector:string}
export interface ConnectionDeclaration {a:Endpoint;b:Endpoint;meta:SourceMeta}
export interface ClassDeclaration {id:string;kind:'Elementary'|'Composite'|'Extension';inputs:ConnectorDeclaration[];outputs:ConnectorDeclaration[];parameters:ParameterDeclaration[];constants:ParameterDeclaration[];body:{instances:InstanceDeclaration[];connections:ConnectionDeclaration[]}|null;breaks_algebraic_loop:boolean;meta:SourceMeta}
export interface InspectionCatalog {classes:Record<string,ClassDeclaration>;enumerations:Record<string,{id:string;members:string[];meta:SourceMeta}>;meta:SourceMeta;editor_templates:{id:string;graph:import('@ace-iot/cdl-diagram').Block;creatable:boolean}[]}
export interface InspectedConnector {
  id:string;sourceId:string|null;runtimePath:string|null;mappingResolved:boolean;resolvedDimensions:number[]|null;elements:{id:string;runtimePath:string|null}[];
  declaration:ConnectorDeclaration
}
export interface InspectedInstance {
  id:string;path:string[];sourceId:string|null;classId:string;
  recognized:boolean;inspectable:boolean;executableElementary:boolean;
  instance:InstanceDeclaration;class:ClassDeclaration;effectiveParameters:Record<string,DeclaredValue>;
  connectors:InspectedConnector[];connections:{id:string;sourceId:string|null;a:string;b:string;declaration:ConnectionDeclaration}[]
}
export type InspectionResult = {
  ok:true;schemaVersion:1;inspectionVersion:string;runtimePathConvention:'cdl-exec-dot-v1';rootId:string;
  model:import('@ace-iot/cdl-diagram').Block;instances:InspectedInstance[];diagnostics:InspectionDiagnostic[]
} | {ok:false;schemaVersion:1;diagnostics:InspectionDiagnostic[]}
export interface Inspector {
  inspectCxf(source:string):InspectionResult
  catalog():InspectionCatalog
}
/** Works in browser and module workers. Every call creates independent WASM state. */
export async function createInspector(input:URL|string|Response|BufferSource|WebAssembly.Module=new URL('../wasm/cdl_inspect_bg.wasm',import.meta.url)):Promise<Inspector> {
  const bindings=createBindings()
  await bindings.init({module_or_path:input})
  return {inspectCxf(source){return JSON.parse(bindings.inspect(source)) as InspectionResult},catalog(){return JSON.parse(bindings.catalog())}}
}
