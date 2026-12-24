# What the next operator needs

**Current state** · Local comparison and the labelled demo work without credentials. The public repo contains no issued key, live output, judge credential or public application URL. The team has requested access. No provider jobs have been made. The actual credit balance is unknown. Do not start a second registration just to repeat the request.

## When the organizer responds

1. **Peach** · Confirm that this is the free event allocation, with no payment method, overage billing or paid fallback. Verify restrictions, date of expiry and permission for judge access. If unclear, leave live mode off and ask the organizer. Keep the original message private.
2. **Service owner** · Use a trusted local process outside CI. Configure only the private environment described in [the server guide](../../backend/README.md#configuration-and-private-deployment). Set `CLOTHSY_API_KEY` privately. Use an independent random `POCKETFIT_ACCESS_CODE` of at least 16 printable non-space characters, and a third `POCKETFIT_ADMIN_TOKEN` of at least 24 for quota inspection. Do not expose either privileged credential to a browser. The judge code is the only value a tester may enter.
3. **Check before any photo** · Inspect [account scope and credits](https://clothsyai.fabricvton.com/docs/api/endpoints/account) with a private read-only request. The following PowerShell block reads an existing process variable. It prints only a validated count. Never paste the key into a command, chat or browser.

```powershell
if ([string]::IsNullOrWhiteSpace($env:CLOTHSY_API_KEY)) { throw 'No issued key configured' }
try {
    $account = Invoke-RestMethod -Method Get -MaximumRedirection 0 -TimeoutSec 15 -Uri 'https://api.clothsyai.fabricvton.com/api/v1/account' -Headers @{Authorization = "Bearer $env:CLOTHSY_API_KEY"} -ErrorAction Stop
} catch { throw 'Balance unavailable. Keep live mode disabled.' }
if ($account.scope -ne 'key' -or [int]$account.credits -le 30) { throw 'Check scope and protect the judge reserve' }
Write-Output ([int]$account.credits)
```

4. **One controlled request** · Set `POCKETFIT_POOL=smoke`, `POCKETFIT_TRYON_MODE=live` and a persistent private `POCKETFIT_DATA_DIR` outside the static root. Confirm the app is running a single process with correct [health and origin](deployment.md). Health reports configuration only. Check the private local ledger before and after the attempt.
5. **Adult operator** · Use a personal, fully clothed photograph alone with rights to both images. Read the 35/90-day notice and opt in personally. Inspect the cutout. Submit one new job. Record only date, revision, dimensions, mode, timings, terminal status, count changes and any sanitized error. Preserve original label and provenance. No raw data or links in shared logs.
6. **Recovery** · If a job times out, check that same request. Reconcile uncertain reservations before any new submission. Never delete the ledger, use a second key or buy additional capacity to bypass a stop. Return to mock and keep the fit workflow available if the contract is different. [Handling guide](../../backend/README.md).
7. **Judging** · After successful verification and separate release permission, confirm the approved deployment from a fresh phone profile. Use the judge pool and a fresh private judge code. Reserve 30 credits and keep access free through the latest judging end. Do not publish the access code or pass the API key to judges.

## Independent gates

- **Evaluation** · No physical photographs or tape readings were supplied. Use [the field sheet](../../evaluation/field-sheet.pdf) and [study procedure](../../evaluation/README.md#future-physical-study). Prioritize flat tops, both side measurements of the scale and two independent tape readings. Keep the inventory private.
- **Representative** · Confirm both members qualify, capture approved real footage, test the public video and working judge instructions, verify source access and save the [submission receipt](../submission/submission-checklist.md). No publication or submission is automatic.
