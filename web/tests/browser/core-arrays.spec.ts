import { expect, test } from '@playwright/test'

test('indexed core sequence accepts array inputs and executes in the browser worker', async ({ page }) => {
  const errors: string[] = []
  page.on('pageerror', error => errors.push(error.message))
  const graph = {
    name: 'Array sequence', block_type: 'Composite', category: 'composite',
    inputs: [{ name: 'u', type: 'Real', dimensions: [3] }], outputs: [{ name: 'y', type: 'Real' }],
    blocks: [
      { name: 'abs', block_type: 'Buildings.Controls.OBC.CDL.Reals.Abs', inputs: [{ name: 'u', type: 'Real' }], outputs: [{ name: 'y', type: 'Real' }] },
      { name: 'sum', block_type: 'Buildings.Controls.OBC.CDL.Reals.MultiSum', inputs: [{ name: 'u', type: 'Real', dimensions: ['nin'] }], outputs: [{ name: 'y', type: 'Real' }], parameters: [{ name: 'nin', value: 3 }, { name: 'k', value: [1, 2, 3] }] },
    ],
    connections: [{ from: 'u[1]', to: 'abs.u' }, { from: 'abs.y', to: 'sum.u[1]' }, { from: 'u[2]', to: 'sum.u[2]' }, { from: 'u[3]', to: 'sum.u[3]' }, { from: 'sum.y', to: 'y' }],
  }
  await page.goto('/#editor')
  await page.getByRole('button', { name: 'Visual editor', exact: true }).click()
  await page.locator('input[type=file]').setInputFiles({ name: 'arrays.json', mimeType: 'application/json', buffer: Buffer.from(JSON.stringify(graph)) })
  const quick = page.locator('.try-panel')
  await expect(quick.getByLabel('u', { exact: true })).toBeVisible({ timeout: 30_000 })
  await expect(page.locator('.input-ports button').filter({ hasText: /^u\[3\]$/ })).toHaveCount(1)
  await quick.getByLabel('u', { exact: true }).fill('[-4,-2,7]')
  await quick.getByLabel('u', { exact: true }).blur()
  await quick.getByRole('button', { name: 'Run step', exact: true }).click()
  await expect(quick.locator('pre')).toHaveText(/"y": 21/, { timeout: 30_000 })
  expect(errors).toEqual([])
})
