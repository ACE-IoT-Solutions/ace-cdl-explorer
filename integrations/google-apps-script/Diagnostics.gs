/**
 * @OnlyCurrentDoc
 * Read-only: run from the Apps Script editor attached to the results Sheet.
 */
function diagnoseQuizResults() {
  const spreadsheet = SpreadsheetApp.getActiveSpreadsheet();
  if (!spreadsheet) {
    const report = { ok: false, error: 'No bound workbook. Open the destination Sheet, then Extensions > Apps Script.' };
    console.log(JSON.stringify(report, null, 2));
    return report;
  }
  const properties = PropertiesService.getScriptProperties();
  const tabName = properties.getProperty('SHEET_NAME') || 'CDL Quiz Results';
  const tab = spreadsheet.getSheetByName(tabName);
  // Reading this old setting does not open that file or request access to it.
  const legacyTarget = properties.getProperty('SPREADSHEET_ID');
  const helper = typeof getResultsSpreadsheet_ === 'function' ? String(getResultsSpreadsheet_) : '';
  const report = {
    ok: true,
    boundWorkbookName: spreadsheet.getName(),
    boundWorkbookUrl: spreadsheet.getUrl(),
    configuredResultsTab: tabName,
    resultsTabExists: Boolean(tab),
    resultsRowsExcludingHeader: tab ? Math.max(0, tab.getLastRow() - 1) : 0,
    legacyFileTargetConfigured: Boolean(legacyTarget),
    legacyFileTargetMatchesBoundWorkbook: legacyTarget ? legacyTarget === spreadsheet.getId() : null,
    editorReceiverUsesLegacyFileLookup: /openById|openByUrl/.test(helper)
  };
  console.log(JSON.stringify(report, null, 2));
  return report;
}
