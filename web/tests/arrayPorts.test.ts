import assert from 'node:assert/strict'
import { test } from 'node:test'
import { arrayValue, connectorShape, expandedConnectors, parseArrayValue } from '../src/lib/arrayPorts'
import type { Block, Connector } from '../src/lib/types'

test('array inputs expose whole-array and indexed wiring without changing declarations', () => {
  const input: Connector = { name: 'u', type: 'Real', dimensions: ['nin'] }
  const block: Block = { name: 'sum', block_type: 'Buildings.Controls.OBC.CDL.Reals.MultiSum', inputs: [input], parameters: [{ name: 'nin', value: 3 }] }
  assert.deepEqual(expandedConnectors(block, block.inputs).map(p => p.name), ['u', 'u[1]', 'u[2]', 'u[3]'])
  block.parameters![0].value = 2
  assert.deepEqual(expandedConnectors(block, block.inputs).map(p => p.name), ['u', 'u[1]', 'u[2]'])
  assert.deepEqual(input.dimensions, ['nin'])
})
test('protected matrix and table sizes resolve from their parameter data', () => {
  const block: Block = { name: 'matrix', block_type: 'Buildings.Controls.OBC.CDL.Reals.MatrixGain', parameters: [{ name: 'K', value: [[1, 0], [0, 1], [1, 1]] }] }
  assert.deepEqual(connectorShape(block, { name: 'u', type: 'Real', dimensions: ['nin'] }), [2])
  assert.deepEqual(connectorShape(block, { name: 'y', type: 'Real', dimensions: ['nout'] }), [3])
  block.parameters = [{ name: 'table', value: [[0, 1, 2], [60, 3, 4]] }]
  assert.deepEqual(connectorShape(block, { name: 'y', type: 'Real', dimensions: ['nout'] }), [2])
})
test('matrix elements use row-major one-based indices and conditional output sizes', () => {
  const block: Block = { name: 'matrix', block_type: 'Buildings.Controls.OBC.CDL.Reals.MatrixMax', inputs: [{ name: 'u', type: 'Real', dimensions: ['nRow', 'nCol'] }], parameters: [{ name: 'nRow', value: 2 }, { name: 'nCol', value: 3 }, { name: 'rowMax', value: true }] }
  assert.deepEqual(expandedConnectors(block, block.inputs).map(p => p.name), ['u', 'u[1,1]', 'u[1,2]', 'u[1,3]', 'u[2,1]', 'u[2,2]', 'u[2,3]'])
  const output: Connector = { name: 'y', type: 'Real', dimensions: ['if rowMax then size(u,1) else size(u,2)'] }
  assert.deepEqual(connectorShape(block, output), [2])
  block.parameters![2].value = false
  assert.deepEqual(connectorShape(block, output), [3])
})
test('array editing accepts numeric and Boolean data and rejects malformed inputs', () => {
  assert.deepEqual(parseArrayValue('[[1,2],[3,4]]'), [[1, 2], [3, 4]])
  assert.deepEqual(parseArrayValue('[true,false]'), [true, false])
  assert.deepEqual(arrayValue([2, 3], 0), [[0, 0, 0], [0, 0, 0]])
  for (const text of ['{ "a": 1 }', '[null]', '[1e999]', '[']) assert.throws(() => parseArrayValue(text))
})
