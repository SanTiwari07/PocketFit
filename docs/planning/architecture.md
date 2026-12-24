# One origin and two independent decisions

![System diagram](../submission/architecture-diagram.svg)

## Request paths

1. **Client** · The React app owns navigation, consent, temporary image selection and saved comparisons. Canvas redraws the approved region as an upright JPEG. Hash navigation contains only view names and local random item IDs. The cached shell serves immutable local assets.
2. **Analysis** · Axum serves static app files and the [same-origin API](api-contracts.md). A bounded CPU worker decodes a crop. The [vision library](../../backend/vision/README.md) locates the reference and landmarks and returns a session ID, measurements, diagnostics and an optional cutout. Editing sends coordinates and the same opaque ID. The server owns the original pixels until expiry.
3. **Fit** · A stateless request receives only comparable measurements, garment attributes, margins and preferences. It has no link to generated pixels or a credit ledger. The browser can save the result immediately.
4. **Optional style** · The client presents the cutout, accepts an adult portrait and asks for separate transmission and cache choices. The server authenticates the session and access code. A live job validates quota and calls a fixed external host. The asynchronous response contains an opaque local ID. Reopen the same job after a polling interruption. The server returns original result bytes with attribution shown by the client.
5. **Control and cleanup** · Server restart clears sessions and cached media. A private SQLite ledger persists reservations. In-flight work may finish after deletion. Session checks prevent it restoring the result to a cleared session.

## Why one process

A single in-memory session store bounds working images and active tasks. Multiple replicas would split job ownership, retry suppression and rate limits. If horizontal scaling becomes necessary, first centralize those operations and verify isolation. For now keep one process behind one HTTPS origin. Static assets may be cached. API responses, photos and signed links stay outside any shared cache.

## Failure boundaries

A missing marker blocks scale until correction or tape. A missing key blocks live appearance only. A network outage leaves the warmed shell and saved snapshots readable. A failed save keeps the result view and explains storage recovery. See [data lifetimes](data-model.md), [trust checks](privacy-and-security.md) and [operational limits](../../backend/README.md).
