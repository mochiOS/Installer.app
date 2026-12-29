# mochiOS Kinako Installer

Installer uses native AppCore/ViewKit components. Product UI is English. All
legal and disclosure bodies in this build are external UTF-8 placeholders whose
exact contents are `abcdef`, without a trailing newline. They are not legal
text authored by this implementation.

## Preview and build

`./scripts/dev/preview-app.sh installer run` supports the same Cargo patch options
as other apps. `mmake ui` includes Installer in the Linux desktop catalogue.
`mmake installer` remains the native target. Preview requires no login and never
obtains raw disk authority. UI and model tests cover all thirteen pages, consent
gates/edits, safe target selection, final confirmation, and failure paths.

- [Installer structure and offline installation](docs/installation.md)
- [Background operations and consent](docs/consent.md)
