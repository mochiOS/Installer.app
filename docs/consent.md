# Background operations and consent

## Background operations

Disk discovery, read-only storage validation, installation and restart use
AppCore's bounded `TaskScope`. Progress is coalesced and completion is delivered
on the UI thread; painting no longer polls a channel or requests a 50ms timer.
The controller owns the scope and callbacks hold only a weak controller reference.

Read-only validation may be abandoned by closing the window. Cancellation is
checked before and after validation, and a cancelled result cannot publish a plan.
Validation failure leaves Continue disabled until a valid plan is obtained.
Installation has no cancellation checkpoints after it starts: closing is blocked
until its actual result is delivered, and neither full progress nor worker failure
is treated as verified success. Failed submission clears the busy state and
displays an error. The native installation enablement guard remains unchanged.

## Consent and future consumers

Shared device records live in the standalone `mochios-device-consent` library;
AppCore contains no installer-specific consent API. See
`tools/devkit/docs/device-consent.md` for gate, persistence, withdrawal, queue and
update requirements. Installer state is in memory until a verified installation
has reached target persistence; it never writes consent into the running system.
AppStore terms are outside this wizard and must be handled at first AppStore use.

## Optional data choices

The three independent pages are **Usage & Diagnostics**, **Crash Reports** and
**Update Results**. Each starts unselected. Agree/Disagree changes only the
in-memory draft; Continue commits the decision, timestamp and category-specific
policy version. Disagreement never blocks installation or OS updates. Back and
summary edits preserve the other choices and the legal-document receipts.

Each page loads its summary and all six expandable disclosure bodies from
external `abcdef` files. See `tools/devkit/docs/data-consent-contract.md` for the
AdminDashboard/client audit; no real privacy explanation is authored here.
Schema 2 does not reuse legacy category grants. No receipt is uploaded to the
dashboard. Settings UI and a new retention/re-consent queue remain out of scope.
