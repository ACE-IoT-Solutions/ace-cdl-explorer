import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import init, { Simulation, execute_json, validate_json, cxf_import, cxf_export, block_catalog, aligned_step } from '../web/src/wasm/ace_cdl_wasm.js'

await init({ module_or_path: readFileSync(new URL('../web/src/wasm/ace_cdl_wasm_bg.wasm', import.meta.url)) })

function recordedRows(sim, steps) {
  const rows = []
  for (let remaining = steps; remaining > 0;) {
    const count = Math.min(remaining, 672)
    rows.push(...JSON.parse(sim.step_chunk(count)).rows)
    remaining -= count
  }
  return rows
}

for (const [file, expected] of [
  ['obc_zone_status.json', 'yEndSetUp'],
  ['vav_composite_template.json', 'damper_position'],
]) {
  const graph = JSON.parse(readFileSync(new URL(`../web/public/examples/${file}`, import.meta.url)))
  assert.deepEqual(JSON.parse(validate_json(JSON.stringify(graph))), [], `${file} graph validation`)
  const inputs = Object.fromEntries(graph.inputs.map(port => [port.name,
    port.type === 'Boolean' ? false : port.unit === '°C' ? 22 : 1]))
  const result = JSON.parse(execute_json(JSON.stringify(graph), JSON.stringify(inputs), 900))
  assert.ok(Object.hasOwn(result, expected), `${file} missing ${expected}`)
  console.log(`WASM quick test passed: ${file}`)
}

const lowThreshold = {
  name:'minimum_discharge',block_type:'Buildings.Controls.OBC.CDL.Reals.LessThreshold',
  inputs:[{name:'u',type:'Real'}],outputs:[{name:'y',type:'Boolean'}],
  parameters:[{name:'t',value:10},{name:'h',value:0.25}],
}
assert.deepEqual(JSON.parse(validate_json(JSON.stringify(lowThreshold))), [], 'LessThreshold validation')
for(const [value,expected] of [[9.9,true],[10.1,false]]){
  const actual=JSON.parse(execute_json(JSON.stringify(lowThreshold),JSON.stringify({u:value}),60))
  assert.equal(actual.y,expected,`WASM LessThreshold at ${value} °C`)
}
console.log('WASM CDL LessThreshold passed')

const pidWithReset = {
  name:'controller',block_type:'Buildings.Controls.OBC.CDL.Reals.PIDWithReset',
  inputs:[{name:'u_s',type:'Real'},{name:'u_m',type:'Real'},{name:'trigger',type:'Boolean'}],
  outputs:[{name:'y',type:'Real'}],
  parameters:[{name:'controllerType',value:'P'},{name:'k',value:0.5},{name:'yMin',value:0},{name:'yMax',value:1}],
}
assert.deepEqual(JSON.parse(validate_json(JSON.stringify(pidWithReset))), [], 'PIDWithReset P validation')
assert.equal(JSON.parse(execute_json(JSON.stringify(pidWithReset),JSON.stringify({u_s:1,u_m:0,trigger:false}),1)).y,0.5)
console.log('WASM CDL PIDWithReset P passed')

const pid = { ...pidWithReset, block_type:'Buildings.Controls.OBC.CDL.Reals.PID',
  inputs:pidWithReset.inputs.filter(port => port.name !== 'trigger') }
assert.deepEqual(JSON.parse(validate_json(JSON.stringify(pid))), [], 'PID P validation')
assert.equal(JSON.parse(execute_json(JSON.stringify(pid),JSON.stringify({u_s:1,u_m:0}),1)).y,0.5)
console.log('WASM CDL PID without trigger passed')

const weather = readFileSync(new URL('../web/public/examples/weather_2025.json', import.meta.url), 'utf8')
for (const file of ['four_pipe_building.json', 'four_pipe_g36.json']) {
  const graph = readFileSync(new URL(`../web/public/examples/${file}`, import.meta.url), 'utf8')
  const sim = new Simulation(graph, weather,
    file === 'four_pipe_g36.json' ? '{"return_air_relative_humidity":0.5}' : '{}')
  try {
    assert.equal(sim.effective_step_seconds(), file === 'four_pipe_g36.json' ? 15 : 900,
      `${file} resolves its editable CDL timing in WebAssembly`)
    if (file === 'four_pipe_g36.json')
      sim.set_traces(JSON.stringify([
        'FourPipeG36Controls|outdoor_air_enthalpy_kj_kg',
        'FourPipeG36Controls|ahu_1_return_air_enthalpy_kj_kg',
        'FourPipeG36Controls|ahu_1_return_air_temp',
      ]))
    const first = JSON.parse(sim.step_chunk(900 / sim.effective_step_seconds()))
    assert.ok(Array.isArray(first.rows), `${file} first simulation step`)
    const row = first.rows[0]
    if (file === 'four_pipe_g36.json') {
      const sample = JSON.parse(weather)[0]
      const saturation = 610.94 * Math.exp(17.625 * sample.outdoor_c / (sample.outdoor_c + 243.04))
      const vapor = sample.relative_humidity * saturation
      const ratio = 0.62198 * vapor / (101325 - vapor)
      const expected = 1.006 * sample.outdoor_c + ratio * (2501 + 1.86 * sample.outdoor_c)
      assert.ok(Math.abs(row.traces['FourPipeG36Controls|outdoor_air_enthalpy_kj_kg'] - expected) < 1e-9,
        'G36 WebAssembly uses quarter-hour humidity for raw outdoor enthalpy')
      const returnC = row.traces['FourPipeG36Controls|ahu_1_return_air_temp']
      const returnSaturation = 610.94 * Math.exp(17.625 * returnC / (returnC + 243.04))
      const returnVapor = 0.5 * returnSaturation
      const returnRatio = 0.62198 * returnVapor / (101325 - returnVapor)
      const expectedReturn = 1.006 * returnC + returnRatio * (2501 + 1.86 * returnC)
      assert.ok(Math.abs(row.traces['FourPipeG36Controls|ahu_1_return_air_enthalpy_kj_kg'] - expectedReturn) < 1e-9,
        'G36 WebAssembly preserves the explicit fixed return-humidity override')
      assert.ok(Number.isFinite(row.zone_relative_humidity[0]), 'G36 WebAssembly records modeled zone humidity')
    }
    assert.ok(Number.isFinite(row.heat_pump_part_load_fraction), `${file} physical part load available`)
    assert.equal(row.heat_pump_heating_available_capacity_kw, row.heat_pump_available_capacity_kw, `${file} flat default heating capacity curve`)
    assert.equal(row.heat_pump_cooling_available_capacity_kw, row.heat_pump_available_capacity_kw, `${file} flat default cooling capacity curve`)
    assert.equal(row.heat_pump_cop_multiplier, 1, `${file} flat default COP curve`)
    assert.equal(row.heat_pump_hot_water_cop_multiplier, 1, `${file} flat default hot-water COP curve`)
    assert.equal(row.heat_pump_chilled_water_cop_multiplier, 1, `${file} flat default chilled-water COP curve`)
    assert.ok(Object.hasOwn(row, 'hot_water_bypass_flow_kg_s'), `${file} bypass flow available`)
    assert.ok(Object.hasOwn(row, 'ahu_1_hot_water_flow_kg_s'), `${file} coil branch flow available`)
    assert.ok(Object.hasOwn(row, 'hot_water_reheat_flow_kg_s'), `${file} reheat branch flow available`)
    assert.ok(Object.hasOwn(row, 'ahu_1_cooling_coil_condensate_kg_s'), `${file} physical condensate available`)
    assert.equal(row.zone_condensate_kg_s.length, 10, `${file} zone condensate values available`)
    assert.equal(row.zone_condensation_heat_kw.length, 10, `${file} zone condensation heat values available`)
    const ahu1Flow = row.zone_airflow.slice(0, 5).reduce((sum, value) => sum + value, 0)
    if (ahu1Flow > 0) {
      const airEnergyKw = 1.2 * ahu1Flow *
        (row.ahu_1_supply_air_enthalpy_kj_kg - row.ahu_1_mixed_air_enthalpy_kj_kg)
      const waterEnergyKw = row.ahu_1_heating_coil_delivered_kw - row.ahu_1_cooling_coil_delivered_kw
      assert.ok(Math.abs(airEnergyKw - waterEnergyKw) < 1e-3,
        `${file} AHU 1 moist-air enthalpy reconciles with coil water energy`)
    }
    const hotBranches = row.hot_water_bypass_flow_kg_s + row.ahu_1_hot_water_flow_kg_s + row.ahu_2_hot_water_flow_kg_s + row.hot_water_reheat_flow_kg_s
    assert.ok(Math.abs(hotBranches - row.hot_water_actual_flow_kg_s) < 1e-9, `${file} hot branch flow balance`)
    console.log(`WASM building step passed: ${file}`)
  } finally {
    sim.free()
  }
}

const jointMap = {
  outdoor_c:[10],hot_water_c:[45],chilled_water_c:[7],load_fraction:[0,1],
  values:[0,1].map(() => ({heating_capacity_fraction:0.75,cooling_capacity_fraction:0.5,heating_cop:2.5,cooling_cop:4})),
}
const jointRatioMap = {
  ...jointMap,
  simultaneous_heating_fraction: [0.2, 0.8],
  values: jointMap.values.map(value => ({...value, simultaneous_cop_by_heating_fraction: [5, 7]})),
}
const jointGraph = readFileSync(new URL('../web/public/examples/four_pipe_building.json', import.meta.url), 'utf8')
assert.throws(() => new Simulation(jointGraph, weather, JSON.stringify({heat_pump_joint_performance:{...jointMap,values:[]}})),
  'WASM rejects incomplete joint performance grids')
const jointSim = new Simulation(jointGraph, weather, JSON.stringify({heat_pump_joint_performance:jointMap}))
try {
  const row = JSON.parse(jointSim.step_chunk(1)).rows[0]
  assert.equal(row.heat_pump_heating_available_capacity_kw,60)
  assert.equal(row.heat_pump_cooling_available_capacity_kw,40)
  assert.equal(row.heat_pump_heating_cop,2.5)
  assert.equal(row.heat_pump_cooling_cop,4)
  console.log('WASM joint heat-pump performance map passed')
} finally { jointSim.free() }
const jointRatioSim = new Simulation(jointGraph, weather, JSON.stringify({heat_pump_joint_performance:jointRatioMap}))
try {
  const row = JSON.parse(jointRatioSim.step_chunk(1)).rows[0]
  assert.equal(row.heat_pump_heating_available_capacity_kw, 60)
  assert.equal(row.heat_pump_cooling_available_capacity_kw, 40)
  console.log('WASM joint heat-pump ratio curve passed')
} finally { jointRatioSim.free() }

const modeledG36 = new Simulation(
  readFileSync(new URL('../web/public/examples/four_pipe_g36.json', import.meta.url), 'utf8'),
  weather, '{}')
try {
  const enthalpyTrace = 'FourPipeG36Controls|ahu_1_return_air_enthalpy_kj_kg'
  const temperatureTrace = 'FourPipeG36Controls|ahu_1_return_air_temp'
  modeledG36.set_traces(JSON.stringify([enthalpyTrace, temperatureTrace]))
  const row = JSON.parse(modeledG36.step_chunk(900 / modeledG36.effective_step_seconds())).rows[0]
  const returnC = row.traces[temperatureTrace]
  const returnRh = row.ahu_1_return_air_relative_humidity
  const saturation = 610.94 * Math.exp(17.625 * returnC / (returnC + 243.04))
  const vapor = returnRh * saturation
  const ratio = 0.62198 * vapor / (101325 - vapor)
  const expected = 1.006 * returnC + ratio * (2501 + 1.86 * returnC)
  assert.ok(Math.abs(row.traces[enthalpyTrace] - expected) < 1e-8,
    'WASM modeled return RH matches the raw CDL enthalpy input')
  console.log('WASM modeled return humidity passed')
} finally {
  modeledG36.free()
}

const buildingGraph = readFileSync(new URL('../web/public/examples/four_pipe_building.json', import.meta.url), 'utf8')
const designRuns = [
  new Simulation(buildingGraph, weather, '{}'),
  new Simulation(buildingGraph, weather, JSON.stringify({terminal_design_flow:[0.25,...Array(9).fill(0.95)]})),
]
try {
  const [normal, reduced] = designRuns.map(sim => JSON.parse(sim.step_chunk(36)).rows[35])
  assert.ok(normal.zone_airflow[0] > reduced.zone_airflow[0], 'WASM physical VAV capacity changes delivered flow')
  console.log('WASM per-zone VAV design airflow passed')
} finally {
  for (const sim of designRuns) sim.free()
}
assert.throws(() => new Simulation(buildingGraph, weather, JSON.stringify({
  terminal_reheat_valve_stroke_seconds: [-1,...Array(9).fill(0)],
})), /Invalid building assumptions/, 'WASM rejects negative VAV valve stroke')
assert.throws(() => new Simulation(buildingGraph, weather, JSON.stringify({
  ahu_heating_coil_valve_stroke_seconds: [3601,0],
})), /Invalid building assumptions/, 'WASM rejects AHU coil valve stroke beyond the physical range')
assert.throws(() => new Simulation(buildingGraph, weather, JSON.stringify({
  ahu_coil_valve_faults: [{ahu:1,service:'water',stuck_position:0,start_hour:0,duration_hours:1}],
})), /Invalid building assumptions/, 'WASM rejects an unknown AHU coil valve fault service')

const fanRuns = [
  new Simulation(buildingGraph, weather, '{}'),
  new Simulation(buildingGraph, weather, JSON.stringify({ahu_fan_design_airflow:[1,5]})),
]
try {
  const [normal, reduced] = fanRuns.map(sim => JSON.parse(sim.step_chunk(36)).rows[35])
  assert.ok(normal.zone_airflow[0] > reduced.zone_airflow[0], 'WASM AHU physical fan capacity changes delivered flow')
  console.log('WASM per-AHU fan design airflow passed')
} finally {
  for (const sim of fanRuns) sim.free()
}

const occupiedWeather = JSON.stringify(Array(35_040).fill({
  outdoor_c:28, solar_kw:0, internal_kw:100, occupied:true,
}))
const g36Graph = readFileSync(new URL('../web/public/examples/four_pipe_g36.json', import.meta.url), 'utf8')
assert.throws(() => new Simulation(g36Graph, occupiedWeather, JSON.stringify({
  zone_design_occupants:[1001,...Array(9).fill(8)],
})), 'WASM rejects out-of-range per-zone design population')
assert.throws(() => new Simulation(g36Graph, occupiedWeather, JSON.stringify({
  zone_air_volume_m3_by_zone:[0,...Array(9).fill(250)],
})), 'WASM rejects out-of-range per-zone air volume')
assert.throws(() => new Simulation(g36Graph, occupiedWeather, JSON.stringify({
  occupant_sensible_heat_kw_per_person:0.31,
})), 'WASM rejects out-of-range occupant sensible heat')
assert.throws(() => new Simulation(g36Graph, occupiedWeather, JSON.stringify({
  pollution_on_duration_s:604801,
})), 'WASM rejects pollution On periods longer than one week')
assert.throws(() => new Simulation(g36Graph, occupiedWeather, JSON.stringify({
  air_quality_events:[{pollutant:'pm25',value:-1,start_hour:0,duration_hours:1}],
})), 'WASM rejects invalid raw air-quality events')
console.log('WASM per-zone physical input validation passed')
const sensorFaultRun = new Simulation(g36Graph, occupiedWeather, JSON.stringify({
  occupant_count_events:[{zone:1,count:8,start_hour:0,duration_hours:0.25}],
  occupancy_sensor_events:[{zone:1,present:false,start_hour:0,duration_hours:0.25}],
  occupancy_count_sensor_events:[{zone:1,count:0,start_hour:0,duration_hours:0.25}],
}))
try {
  const row = JSON.parse(sensorFaultRun.step_chunk(900 / sensorFaultRun.effective_step_seconds())).rows[0]
  assert.equal(row.zone_presence_raw[0], 0, 'binary occupancy sensor reports absent')
  assert.equal(row.zone_occupant_count_actual[0], 8, 'physical occupants remain present')
  assert.equal(row.zone_occupant_count_sensor[0], 0, 'count sensor can falsely report no occupants')
  assert.ok(Number.isFinite(row.zone_occupant_sensible_heat_kw[0]), 'physical occupant heat is recorded')
  assert.ok(row.zone_co2_ppm[0] > 420, 'physical occupants still generate CO2')
  console.log('WASM physical occupants are separate from sensor faults')
} finally {
  sensorFaultRun.free()
}
const startupRuns = [
  new Simulation(g36Graph, occupiedWeather, JSON.stringify({zone_capacity_kwh_per_k:0.5})),
  new Simulation(g36Graph, occupiedWeather, JSON.stringify({zone_capacity_kwh_per_k:0.5,ahu_fan_startup_seconds:[1200,0]})),
]
try {
  const normal = JSON.parse(startupRuns[0].step_chunk(3 * 900 / startupRuns[0].effective_step_seconds())).rows
  const delayed = JSON.parse(startupRuns[1].step_chunk(3 * 900 / startupRuns[1].effective_step_seconds())).rows
  assert.ok(normal[0].ahu_1_actual_fan_speed > 0, 'WASM fan runs with zero physical start delay')
  assert.equal(delayed[0].ahu_1_actual_fan_speed, 0, 'WASM motor proof waits for startup time')
  assert.ok(delayed[2].ahu_1_actual_fan_speed > 0, 'WASM motor proves on after startup time')
  console.log('WASM physical AHU fan startup feedback passed')
} finally {
  for (const sim of startupRuns) sim.free()
}

const sensorRuns = [
  new Simulation(g36Graph, occupiedWeather, JSON.stringify({zone_capacity_kwh_per_k:0.5})),
  new Simulation(g36Graph, occupiedWeather, JSON.stringify({
    zone_capacity_kwh_per_k:0.5,
    fan_speed_sensor_events:[{ahu:1,bias:-0.5,start_hour:0,duration_hours:1}],
  })),
]
try {
  const [normal, biased] = sensorRuns.map(sim => JSON.parse(sim.step_chunk(900 / sim.effective_step_seconds())).rows[0])
  assert.equal(normal.ahu_1_actual_fan_speed, biased.ahu_1_actual_fan_speed,
    'WASM sensor bias leaves physical fan speed unchanged')
  assert.equal(normal.delivered_airflow, biased.delivered_airflow,
    'WASM sensor bias leaves physical airflow unchanged')
  assert.ok(biased.ahu_1_measured_fan_speed < biased.ahu_1_actual_fan_speed,
    'WASM sensor bias changes only feedback')
  console.log('WASM fan-speed sensor disturbance passed')
} finally {
  for (const sim of sensorRuns) sim.free()
}

const damperSensorRuns = [
  new Simulation(g36Graph, occupiedWeather, '{}'),
  new Simulation(g36Graph, occupiedWeather, JSON.stringify({
    ahu_damper_sensor_events:[{ahu:1,damper:'outdoor',bias:0.8,start_hour:0,duration_hours:1}],
  })),
]
try {
  const [normal, biased] = damperSensorRuns.map(sim => JSON.parse(sim.step_chunk(900 / sim.effective_step_seconds())).rows[0])
  assert.equal(normal.ahu_1_actual_outdoor_damper_position, biased.ahu_1_actual_outdoor_damper_position,
    'WASM position sensor bias leaves the physical damper unchanged')
  assert.equal(normal.ahu_1_outdoor_air_fraction, biased.ahu_1_outdoor_air_fraction,
    'WASM position sensor bias leaves physical mixing unchanged')
  assert.ok(biased.ahu_1_measured_outdoor_damper_position > biased.ahu_1_actual_outdoor_damper_position,
    'WASM position sensor bias changes the measured feedback')
  console.log('WASM AHU damper-position sensor disturbance passed')
} finally {
  for (const sim of damperSensorRuns) sim.free()
}

const valveSensorRuns = [
  new Simulation(g36Graph, occupiedWeather, '{}'),
  new Simulation(g36Graph, occupiedWeather, JSON.stringify({
    terminal_valve_sensor_events:[{zone:1,bias:0.8,start_hour:0,duration_hours:1}],
  })),
]
try {
  const [normal, biased] = valveSensorRuns.map(sim => JSON.parse(sim.step_chunk(900 / sim.effective_step_seconds())).rows[0])
  assert.equal(normal.zone_actual_reheat_valve_position[0], biased.zone_actual_reheat_valve_position[0],
    'WASM valve sensor bias leaves the physical stem unchanged')
  assert.equal(normal.zone_discharge_c[0], biased.zone_discharge_c[0],
    'WASM valve sensor bias leaves physical discharge heat unchanged')
  assert.ok(biased.zone_measured_reheat_valve_position[0] > biased.zone_actual_reheat_valve_position[0],
    'WASM valve sensor bias changes the measured position')
  console.log('WASM VAV reheat position sensor disturbance passed')
} finally {
  for (const sim of valveSensorRuns) sim.free()
}

const mixedAirSensorRun = new Simulation(g36Graph, occupiedWeather, JSON.stringify({
  ahu_mixed_air_sensor_events:[{ahu:1,bias_c:5,start_hour:0,duration_hours:1}],
}))
try {
  const row = JSON.parse(mixedAirSensorRun.step_chunk(900 / mixedAirSensorRun.effective_step_seconds())).rows[0]
  assert.ok(Math.abs(row.ahu_1_measured_mixed_air_c - row.ahu_1_mixed_air_c - 5) < 1e-9,
    'WASM mixed-air sensor bias is separate from physical mixed-air temperature')
  console.log('WASM AHU mixed-air sensor disturbance passed')
} finally {
  mixedAirSensorRun.free()
}

const pumpRuns = [
  new Simulation(buildingGraph, weather, '{}'),
  new Simulation(buildingGraph, weather, JSON.stringify({
    water_pump_design_flow_kg_s:[2,4.31], water_pump_shutoff_pressure_pa:[40000,80000],
  })),
]
try {
  const [normal, reduced] = pumpRuns.map(sim => JSON.parse(sim.step_chunk(36)).rows[35])
  assert.ok(normal.hot_water_flow_kg_s > reduced.hot_water_flow_kg_s,
    'WASM physical pump curve changes delivered hot-water flow')
  assert.ok(normal.hot_water_differential_pressure_pa > reduced.hot_water_differential_pressure_pa,
    'WASM physical pump curve changes measured remote pressure')
  console.log('WASM physical water pump curves passed')
} finally {
  for (const sim of pumpRuns) sim.free()
}

assert.throws(() => new Simulation(buildingGraph, weather, JSON.stringify({water_volume_kg:[0,5000]})),
  'WASM rejects a nonphysical loop volume')
const volumeRuns = [
  new Simulation(buildingGraph, weather, '{}'),
  new Simulation(buildingGraph, weather, JSON.stringify({water_volume_kg:[10000,10000]})),
]
try {
  const [normal, large] = volumeRuns.map(sim => JSON.parse(sim.step_chunk(96)).rows[95])
  assert.equal(large.water_capacity_kwh_per_k[0], 2 * normal.water_capacity_kwh_per_k[0])
  assert.notEqual(large.water_interval_end_c[0], normal.water_interval_end_c[0],
    'WASM configurable water mass changes physical temperature response')
  for (const row of [normal, large]) {
    const stored = (row.water_interval_end_c[0] - row.water_interval_start_c[0]) * row.water_capacity_kwh_per_k[0]
    const net = row.water_interval_source_kwh[0] - row.water_interval_delivered_kwh[0]
    assert.ok(Math.abs(stored - net) < 1e-8, 'WASM interval hot-water storage conserves energy')
  }
  console.log('WASM configurable water volumes passed')
} finally {
  for (const sim of volumeRuns) sim.free()
}

const g36PumpFault = new Simulation(
  readFileSync(new URL('../web/public/examples/four_pipe_g36.json', import.meta.url), 'utf8'),
  weather,
  JSON.stringify({ water_pump_faults:[{ loop_name:'hot', start_hour:7.75, duration_hours:0.5 }] }),
)
try {
  const rows = recordedRows(g36PumpFault, 34 * 900 / g36PumpFault.effective_step_seconds())
  assert.equal(rows[31].hot_water_pump_running, 0, 'WASM physical pump motor stops during fault')
  assert.equal(rows[31].hot_water_flow_kg_s, 0, 'WASM stopped pump has no measured flow')
  assert.equal(rows[33].hot_water_pump_running, 1, 'WASM physical pump motor recovers')
  console.log('WASM physical pump status feedback passed')
} finally {
  g36PumpFault.free()
}

const g36PumpRestart = new Simulation(g36Graph, weather, JSON.stringify({
  water_pump_faults:[{ loop_name:'hot', start_hour:7.75, duration_hours:0.5 }],
  water_pump_startup_seconds:[1200,0],
}))
try {
  const rows = recordedRows(g36PumpRestart, 36 * 900 / g36PumpRestart.effective_step_seconds())
  assert.equal(rows[33].hot_water_pump_running, 0, 'WASM pump proof waits after physical restart')
  assert.equal(rows[33].hot_water_flow_kg_s, 0, 'WASM restart delay withholds physical flow')
  assert.equal(rows[35].hot_water_pump_running, 1, 'WASM pump proves on after restart delay')
  console.log('WASM physical pump restart feedback passed')
} finally {
  g36PumpRestart.free()
}

const g36 = JSON.parse(readFileSync(new URL('../web/public/examples/four_pipe_g36.json', import.meta.url)))
const vav = g36.blocks.find(block => block.name === 'zone_01')
const vavInputs = Object.fromEntries(vav.inputs.map(port => [port.name,
  port.type === 'Boolean' ? false : port.type === 'Integer' ? 0 : 22]))
for (const [code, expected] of [[1, 0], [2, 0.95], [3, 0.2], [4, 0.95]]) {
  vavInputs.flow_override_code = code
  const result = JSON.parse(execute_json(JSON.stringify(vav), JSON.stringify(vavInputs), 60))
  assert.equal(result.airflow_request, expected, `WASM G36 VAV override code ${code}`)
}
console.log('WASM G36 VAV airflow overrides passed')

const conventional = JSON.parse(readFileSync(new URL('../web/public/examples/four_pipe_building.json', import.meta.url)))
const conventionalPlant = structuredClone(conventional.blocks.find(block => block.name === 'plant'))
const plantInputs = Object.fromEntries(conventionalPlant.inputs.map(port => [port.name, 0]))
plantInputs.heat_request_kw = 100
plantInputs.cool_request_kw = 100
const sourceStart = JSON.parse(execute_json(JSON.stringify(conventionalPlant), JSON.stringify(plantInputs), 900))
assert.equal(sourceStart.heat_pump_start_command, true, 'WASM CDL commands heat-pump startup')
assert.equal(sourceStart.boiler_start_command, true, 'WASM CDL commands boiler startup')
assert.equal(sourceStart.chiller_start_command, true, 'WASM CDL commands chiller startup')
const startDisabled = structuredClone(conventionalPlant)
startDisabled.blocks.push({name:'start_off',block_type:'Buildings.Controls.OBC.CDL.Logical.Sources.Constant',
  category:'elementary',outputs:[{name:'y',type:'Boolean'}],parameters:[{name:'k',type:'Boolean',value:false}]})
startDisabled.connections = startDisabled.connections.filter(edge => edge.to !== 'heat_pump_start_command')
startDisabled.connections.push({from:'start_off.y',to:'heat_pump_start_command'})
const disabledStart = JSON.parse(execute_json(JSON.stringify(startDisabled), JSON.stringify(plantInputs), 900))
assert.equal(disabledStart.heat_pump_start_command, false, 'WASM follows the edited CDL start command')
assert.equal(disabledStart.heat_pump_heating_kw, sourceStart.heat_pump_heating_kw,
  'editing the start command leaves the thermal request independently inspectable')
const modeOutput = graph => JSON.parse(execute_json(JSON.stringify(graph), JSON.stringify(plantInputs), 900)).heat_pump_requested_mode
assert.equal(modeOutput(conventionalPlant), 3, 'WASM conventional dispatch selects simultaneous mode in CDL')
conventionalPlant.connections = conventionalPlant.connections.filter(edge => edge.to !== 'heat_pump_requested_mode')
conventionalPlant.connections.push({from:'heat_pump_heating_mode_code.y',to:'heat_pump_requested_mode'})
assert.equal(modeOutput(conventionalPlant), 1, 'WASM dispatch follows an edited CDL mode wire')
console.log('WASM conventional CDL heat-pump mode passed')
const preconditioning = conventional.blocks.find(block => block.name === 'conventional_preconditioning_off')
const occupancy = conventional.blocks.find(block => block.name === 'conventional_occupancy_false')
assert.ok(preconditioning && occupancy, 'conventional status must use independent editable CDL blocks')
preconditioning.parameters.find(parameter => parameter.name === 'k').value = true
const edited = new Simulation(JSON.stringify(conventional), weather, '{}')
try {
  const first = JSON.parse(edited.step_chunk(1)).rows[0]
  assert.equal(first.zone_presence_raw[0], 0, 'raw sensor remains exogenous')
  assert.equal(first.preconditioning_mode, 1, 'simulation uses edited CDL mode')
  assert.equal(first.zone_occupied[0], 0, 'mode edit does not change occupancy status')
} finally {
  edited.free()
}
preconditioning.parameters.find(parameter => parameter.name === 'k').value = false
occupancy.parameters.find(parameter => parameter.name === 'k').value = true
const occupancyEdited = new Simulation(JSON.stringify(conventional), weather, '{}')
try {
  const first = JSON.parse(occupancyEdited.step_chunk(1)).rows[0]
  assert.equal(first.preconditioning_mode, 0, 'occupancy edit does not change mode')
  assert.equal(first.zone_occupied[0], 1, 'simulation uses edited CDL occupancy status')
  console.log('WASM conventional CDL status output passed')
} finally {
  occupancyEdited.free()
}
const plant = conventional.blocks.find(block => block.name === 'plant')
plant.blocks.find(block => block.name === 'conventional_heat_pump_start_fault_off')
  .parameters.find(parameter => parameter.name === 'k').value = true
const faultEdited = new Simulation(JSON.stringify(conventional), weather, '{}')
try {
  const first = JSON.parse(faultEdited.step_chunk(1)).rows[0]
  assert.equal(first.plant_heat_pump_start_fault, 1, 'simulation reports edited CDL fault status')
  console.log('WASM conventional CDL source fault status passed')
} finally {
  faultEdited.free()
}


const invalid = JSON.parse(validate_json('{}'))
assert.ok(invalid.length > 0)
for (const diagnostic of invalid) {
  assert.equal(typeof diagnostic.path, 'string')
  assert.equal(typeof diagnostic.code, 'string')
  assert.equal(typeof diagnostic.message, 'string')
}
const catalog = JSON.parse(block_catalog())
const standard = Object.entries(catalog.classes).filter(([id]) => id.startsWith('http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.'))
assert.equal(standard.length, 132)
assert.equal(standard.filter(([, value]) => value.meta.annotations['ace:implemented']).length, 132)
assert.throws(() => cxf_import('{"@context":"https://example.org/remote","@graph":[]}'), error => {
  assert.equal(JSON.parse(String(error))[0].code, 'invalid_document')
  return true
})
for (const file of ['four_pipe_building.json', 'four_pipe_g36.json']) {
  const original = readFileSync(new URL(`../web/public/examples/${file}`, import.meta.url), 'utf8')
  assert.equal(aligned_step(original, 900), file === 'four_pipe_g36.json' ? 15 : 900)
  const cxf = cxf_export(original)
  assert.equal(JSON.parse(cxf)['@context'].qudt, 'http://qudt.org/schema/qudt/')
  const projected = cxf_import(cxf)
  assert.deepEqual(JSON.parse(validate_json(projected)), [], `${file} CXF projection validation`)
  const before = new Simulation(original, weather, '{}')
  const after = new Simulation(projected, weather, '{}')
  try {
    const count = 900 / before.effective_step_seconds()
    assert.equal(after.effective_step_seconds(), before.effective_step_seconds())
    assert.deepEqual(JSON.parse(after.step_chunk(count)), JSON.parse(before.step_chunk(count)), `${file} CXF execution parity`)
  } finally { before.free(); after.free() }
}
console.log('WASM CXF execution, catalog, alignment and structured diagnostics passed')
