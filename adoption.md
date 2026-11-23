# Adoption

| Capability | Batna | Steps | Kabar |
| --- | --- | --- | --- |
| Lesson scheduling | First integration pending | First integration pending | First integration pending |

The starting baselines are Batna `f40bddad`, Steps `8045d541` and Kabar
`d5876ae6`. Their scheduler files are identical. The existing application
module remains an import facade, so the call sites keep their established paths.
To roll back the first consumer integration, revert that consumer's change,
including Cargo.lock, and run the app's checks.

Follow-up packages are selected by a shared contract and real consumer tests.
The next candidates are update display, UI primitives and compatibility
fixtures. Application content, account records and signing keys stay in their
existing repositories or stores.
