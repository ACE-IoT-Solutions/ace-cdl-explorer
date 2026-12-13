import type { Block, Connector, ParameterValue } from './types.js'

/** Resolve the elementary interface's dimension expressions for display. */
export function connectorShape(block: Block, port: Connector): number[] | null {
  const parameter = (name: string): ParameterValue | undefined => block.parameters?.find(p => p.name === name)?.value
  const size = (expression: number | string, depth = 0): number | null => {
    if (depth > 16) return null
    if (typeof expression === 'number') return Number.isInteger(expression) && expression >= 0 ? expression : null
    const direct = parameter(expression)
    if (typeof direct === 'number') return Number.isInteger(direct) && direct >= 0 ? direct : null
    if (/^\d+$/.test(expression)) return Number(expression)
    const gain = parameter('K'), table = parameter('table')
    if (expression === 'nin' && Array.isArray(gain) && Array.isArray(gain[0])) return gain[0].length
    if (expression === 'nout') {
      if (Array.isArray(gain)) return gain.length
      if (Array.isArray(table) && Array.isArray(table[0])) return Math.max(0, table[0].length - 1)
    }
    const conditional = /^if\s+(\w+)\s+then\s+size\(u,\s*([12])\)\s+else\s+size\(u,\s*([12])\)$/.exec(expression.trim())
    if (conditional) {
      const axis = Number(parameter(conditional[1]) === false ? conditional[3] : conditional[2]) - 1
      const input = block.inputs?.find(p => p.name === 'u')
      return input?.dimensions?.[axis] == null ? null : size(input.dimensions[axis], depth + 1)
    }
    return null
  }
  const shape = (port.dimensions ?? []).map(expression => size(expression))
  return shape.some(n => n == null) ? null : shape as number[]
}

/** Keep an array connector and expose its scalar elements as wiring targets. */
export function expandedConnectors(block: Block, ports: Connector[] = []): Connector[] {
  return ports.flatMap(port => {
    const shape = connectorShape(block, port)
    if (!shape?.length) return [port]
    const count = shape.reduce((a, b) => a * b, 1)
    if (count > 256) return [port]
    const elements = Array.from({ length: count }, (_, offset) => {
      const indices = shape.map(() => 0)
      for (let dimension = shape.length - 1; dimension >= 0; dimension--) {
        indices[dimension] = offset % shape[dimension] + 1
        offset = Math.floor(offset / shape[dimension])
      }
      const name = `${port.name}[${indices.join(',')}]`
      return { ...port, name, label: name, dimensions: [] }
    })
    return [{ ...port, label: `${port.label ?? port.name} [${shape.join(' × ')}]` }, ...elements]
  })
}

export function arrayValue(shape: number[], value: number | boolean): ParameterValue[] {
  const [count, ...rest] = shape
  return Array.from({ length: count ?? 0 }, () => rest.length ? arrayValue(rest, value) : value)
}

export function parseArrayValue(text: string): ParameterValue[] {
  const value: unknown = JSON.parse(text)
  const valid = (value: unknown): value is ParameterValue => Array.isArray(value)
    ? value.every(valid)
    : typeof value === 'boolean' || typeof value === 'number' && Number.isFinite(value)
  if (!Array.isArray(value) || !valid(value)) throw new Error('Enter a JSON array of numbers or Booleans.')
  return value
}
