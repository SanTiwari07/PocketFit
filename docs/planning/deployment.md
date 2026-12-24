# Running and distributing PocketFit

## Tested local delivery

The [public source](https://github.com/SanTiwari07/PocketFit) builds [one local process](../../README.md#run-it-yourself). On 21 December 2026 the Windows x64 package was extracted to a new directory with spaces, started using its launcher and checked with a new Chromium profile. The application code was [8f8cf75](https://github.com/SanTiwari07/PocketFit/commit/8f8cf75). The [release benchmark](../../evaluation/runtime-release.json) identifies the production shell. No public application endpoint or external login is configured.

From the project root with the [build prerequisites](implementation.md), a Windows x64 toolchain including its Rust licence files, npm and Chromium installed, run in PowerShell.

```powershell
.\scripts\package-windows.ps1
.\scripts\verify-windows.ps1
```

The first command runs npm ci and a release build, then creates `release/PocketFit-Windows-x64.zip` and an adjacent SHA-256 file. The second expects port 8000 free, checks the digest, opens that exact archive, tests the application, and stops its own process. The [test](../../frontend/scripts/check-portable.mjs) exercises mock mode, scan, a changed verdict, offline viewing and deletion. The ZIP contains no developer environment, source inputs, personal data or runtime credentials. Check new file additions against the allowlist before distributing. The unsigned bundle stays local pending approval. Never override device security controls.

End users extract the full archive and run `START.cmd`, then open [local PocketFit](http://127.0.0.1:8000/). Close the server window to stop. Browser state persists until deletion. The packaged launcher deliberately forces mock mode.

## Alternative container recipe · unverified

The [Dockerfile](../../Dockerfile) builds the client and server separately and runs one unprivileged process. The Docker Desktop Linux engine was unavailable during this build. Test these commands before offering them to a judge.

```sh
docker build -t pocketfit:local .
docker run --rm --name pocketfit -p 127.0.0.1:8000:8000 -v pocketfit-state:/var/lib/pocketfit pocketfit:local
```

Use the same health check and sample walkthrough. The image listens inside the container on all interfaces. Keep host forwarding on loopback. An HTTP LAN address cannot satisfy the phone camera requirement.

## Checklist for a real host

1. Secure explicit approval for an existing no-billing host. Verify CPU, memory, startup delay, data residency, terms, no auto-charging, persistent disk and access through judging. A static host cannot run the API.
2. Terminate HTTPS. Preserve the original Host header, use a single public origin, strip unwanted forwarding headers and enforce upstream and browser timeouts. Permit two 4 MB parts plus 32 KiB framing at the proxy. The app enforces smaller route-specific limits.
3. Keep credentials out of the build, host logs and client. Bind the internal listener privately, protect the SQLite directory, and never map it below the web root. Disable body, cookie, code and query logging. Use one replica.
4. Test the deployed URL anonymously on a phone, including denial, manual entry, edit and deletion. Verify cookies, health, offline and quota persistence on a controlled restart. Then follow [live gates](handoff.md).
5. Record actual host URL, deployed SHA, UTC time, real allowance, free limits, support owner and test expiry privately. Share only the approved route and a separate judge access code over the permitted channel. Fall back to the last tested binary and database together, with live mode disabled if state is uncertain.
