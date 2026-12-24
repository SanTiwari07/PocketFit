# Try PocketFit in five minutes

**Available now** · Open [pocketfit.up.railway.app](https://pocketfit.up.railway.app) on a phone or laptop. It needs no account or payment method. Scanning, fit checks and the closet are open to everyone. A live try-on needs the private access code supplied with our submission, because each one spends a real credit. A copy run locally without a key uses **Demo mode**, which tests progress and recovery without sending a portrait.

## Start

Use the live site, or run it yourself. Follow the [source setup](../../README.md#run-it-yourself) or use the verified Windows archive if supplied directly by Team Peach. Extract the Windows files, run `START.cmd`, wait for the listening message and open [the local app](http://127.0.0.1:8000/) in a fresh browser profile on the same computer. Local [health](http://127.0.0.1:8000/api/health) should report `mock`. If a previous run is open, use that one or stop it before restarting.

## Three decisions with the same shirt

1. Select the rust-coloured camp shirt and **Try a sample**. Check **Reference** to see the detected target. Return to **Garment**. Leave points unchanged for the first comparison.
2. Choose **Check sample fit**. Inspect the chest explanation. For fictional Mira the chest is within the selected range. Choose Eli for **Try a roomier cut** and June for **Check the measurements**. The garment image has stayed the same. The assigned measurements are independent of the three illustrations.
3. In a local copy, open **Style preview** and **Run demo preview**. Confirm the completion label states that no photo or result was generated. The timing panel distinguishes the local workflow. No key is needed.
4. Select Mira again. Save a camp shirt with a note, return home, choose the striped tee and repeat. Open **My closet → Compare**. Swap the sides. Review the difference and combined margin. Reopen a save while offline after the shell has loaded.

## Inspect a correction and a refusal

Return to **Try a sample**. Select an endpoint, move it with arrows or a nudge, apply the changes and review the updated width. No preview is requested. Use **Edit** after a result to revisit the measurements.

Inspect [the recovery test](../../frontend/tests/journey.spec.ts) for a simulated [missing marker](../../fixtures/no-target.jpg). It checks the warning, uncalibrated guides, invalid corner entry and recovery. In a shop, retake the photo if the marker is missing.

To try the fallback directly, an eligible adult can choose **Scan a garment**, set a fictional favourite of 52 cm and consent to local profile storage. Choose **Enter measurements by hand** and enter a synthetic 44 cm width. A roomier cut is suggested. Do not click through the confirmation on someone else’s behalf.

## Finish

Clear test data through **Settings & privacy → Clear all PocketFit data**. Confirm the deletion and close your session. If the network was interrupted, check the cleanup notice. The app never needs a bank card, account login or payment information. Stop the server with Ctrl+C. For a live try-on, use the private judge code in the access code box. Never enter a Clothsy API key.
