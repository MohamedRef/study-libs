# Adoption

| Capability | Batna | Steps | Kabar |
| --- | --- | --- | --- |
| Lesson scheduling | [Merged #1451](https://github.com/MohamedRef/Batna-app/pull/1451) | [Merged #858](https://github.com/MohamedRef/Steps-app/pull/858) | [Merged #755](https://github.com/MohamedRef/Kabar-app/pull/755) |

All three apps pin [scheduler-v0.1.0](https://github.com/MohamedRef/study-libs/tree/scheduler-v0.1.0) at `c90f4410f7cc26b309c4ac9c02eab1c57fb9b129`. The integrations passed their pull request checks. The revision is present on each app’s main branch and is available for its next release.

The starting baselines are Batna `f40bddad`, Steps `8045d541` and Kabar
`d5876ae6`. Their scheduler files are identical. The existing application
module remains an import facade, so the call sites keep their established paths.
To roll back the first consumer integration, revert that consumer's change,
including Cargo.lock, and run the app's checks.

Follow-up packages are selected by a shared contract and real consumer tests.
The next candidates are update display, UI primitives and compatibility
fixtures. Application content, account records and signing keys stay in their
existing repositories or stores.
